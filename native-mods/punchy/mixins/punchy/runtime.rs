// Punchy 3.1b full Rust runtime for Horizon Pocket Edition (iOS & Desktop):
// - 223 authored animation clips + tuning + skeleton attachment pipeline
// - All 21 authored timeline `sound_effects` cues (`SoundCursor`) + weapon/equip/inspect Foley
// - Authored `camera` bone first-person head motion + procedural locomotion sway
// - Touch `INSPECT` HUD pill button for iOS/Android + `/punchy` client command + VI/EN settings
use super::*;
use glam::{EulerRot, Mat4, Quat, Vec3};
use horizon_client::hud::{HudBatch, rgba};
use horizon_core::use_animation::UseAnimation;
use punchy_engine::player::Playback;
use punchy_engine::{Clip, Pose, SoundCursor, actions as action, phases, resources};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    hash::{Hash, Hasher},
    sync::Arc,
};

pub(super) const ID: &str = "punchy";
pub(super) const VERSION: &str = "3.1.0";

thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

#[derive(Default)]
struct State {
    attempted: bool,
    source: Option<resources::Resources>,
    clips: BTreeMap<String, Arc<Clip>>,
    machine: action::ActionMachine,
    consume: phases::ConsumeController,
    mining: phases::MiningController,
    sound_cursor: SoundCursor,
    entry_time: f32,
    tick: i64,
    playback_id: u64,
    stack_keys: Vec<ItemStack>,
    forced_stack: Option<(usize, ItemStack)>,
    consume_hand: action::Hand,
    active: Option<Playback>,
    previous_swings: u32,
    use_down: bool,
    successful_use: Option<action::Hand>,
    mining_attempt: bool,
    offhand_item: bool,
    inspect: bool,
    last_items: [String; 2],
    error: Option<String>,
    main_left: bool,
    render_alpha: f32,
    enabled: bool,
    tuning: Option<punchy_engine::tuning::Tuning>,
    status: String,
    render_count: u64,
    walk_phase: f32,
    prev_walk_phase: f32,
    fall_tilt: f32,
    prev_fall_tilt: f32,
    was_on_ground: bool,
}

fn vietnamese() -> bool {
    horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

pub(super) fn title() -> String {
    format!("Punchy {VERSION}")
}

pub(super) fn description() -> &'static str {
    if vietnamese() {
        "Hoạt ảnh tay góc nhìn thứ nhất kiểu Punchy 3.1b (223 clip vũ khí, công cụ, ăn uống, ngắm vật phẩm) \
         kèm đầy đủ 21 hiệu ứng âm thanh gốc, tiếng vung vũ khí, chuyển động camera và nút Ngắm trên cảm ứng."
    } else {
        "Punchy 3.1b first-person animations (223 clips for weapons, tools, eating, drinking & item inspect) \
         with all 21 authored timeline sounds, weapon Foley, camera bone motion, and touch Inspect button."
    }
}

fn clip_hash(name: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    name.hash(&mut h);
    h.finish()
}

struct Catalog<'a> {
    state: &'a State,
}

impl action::ClipCatalog for Catalog<'_> {
    fn resolve(&self, name: &str, hand: action::Hand) -> Option<action::ClipMeta> {
        let left = self.state.main_left != (hand == action::Hand::Off);
        let side = if left { "left" } else { "right" };
        let handed = format!("{name}_{side}");
        let aliases: &[&str] = match name {
            "use_drink" => &["use_drink2", "drink_loop", "drink_loop2"],
            "use_shield" => &["use_shield"],
            "mining" => &[
                "mining_foward",
                "mining_forward",
                "mining_sideways",
                "mining_digging",
            ],
            "inspect" => &["new_inspect_right", "new_inspect_left"],
            _ => &[],
        };
        let mapped = self
            .state
            .tuning
            .as_ref()
            .and_then(|t| t.animation(&self.state.last_items[hand.index()], name, left));
        let custom = mapped
            .as_ref()
            .and_then(|m| m.name.as_deref())
            .and_then(|n| {
                punchy_engine::tuning::handed_candidates(n, left)
                    .into_iter()
                    .find_map(|n| self.state.clips.get(&n))
            });
        let clip = custom
            .or_else(|| self.state.clips.get(&handed))
            .or_else(|| self.state.clips.get(name))
            .or_else(|| aliases.iter().find_map(|n| self.state.clips.get(*n)))?;
        Some(action::ClipMeta {
            name: clip.name.clone(),
            length: clip.length,
            hold_on_last_frame: clip.hold_on_last_frame,
            dual_handed: punchy_engine::policy::dual_handed(
                clip,
                0.,
                self.state.offhand_item,
                self.state.offhand_item,
            ),
        })
    }
}

fn load(state: &mut State) {
    if state.attempted {
        return;
    }
    state.attempted = true;
    let result = resources::embedded().and_then(|r| {
        let clips = punchy_engine::load_clips(&r.animations)?;
        Ok((r, clips))
    });
    match result {
        Ok((source, clips)) => {
            state.status = if vietnamese() {
                format!("Đã nạp {} clip hoạt ảnh + 21 âm thanh", clips.len())
            } else {
                format!("{} clips + 21 sound cues loaded", clips.len())
            };
            state.clips = clips.into_iter().map(|(k, v)| (k, Arc::new(v))).collect();
            state.tuning = punchy_engine::tuning::Tuning::parse(&source.tuning).ok();
            state.source = Some(source);
            state.error = None;
        }
        Err(e) => {
            state.status = "Bundled animations could not load".into();
            state.error = Some(e);
        }
    }
}

pub(super) fn enabled(game: &Game<'_>) -> bool {
    game.native_on(ID) && game.native_setting(ID, "enabled").as_deref() != Some("false")
}

fn sound_gain(game: &Game<'_>) -> f32 {
    match game.native_setting(ID, "sound_level").as_deref() {
        Some("0") => 0.0,
        Some("1") => 0.55,
        Some("3") => 1.35,
        _ => 1.0,
    }
}

fn sound_level_idx(game: &Game<'_>) -> u8 {
    game.native_setting(ID, "sound_level")
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|&v| v <= 3)
        .unwrap_or(2)
}

fn camera_motion_scale(game: &Game<'_>) -> f32 {
    match game.native_setting(ID, "camera_motion").as_deref() {
        Some("0") => 0.0,
        Some("1") => 0.35,
        Some("3") => 1.0,
        _ => 0.65,
    }
}

fn camera_motion_idx(game: &Game<'_>) -> u8 {
    game.native_setting(ID, "camera_motion")
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|&v| v <= 3)
        .unwrap_or(2)
}

fn touch_inspect_on(game: &Game<'_>) -> bool {
    game.native_setting(ID, "touch_inspect").as_deref() != Some("false")
}

fn global_speed(game: &Game<'_>) -> f32 {
    game.native_setting(ID, "speed")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|s| s.is_finite())
        .unwrap_or(1.0)
        .clamp(0.5, 3.0)
}

fn hand(h: Hand) -> action::Hand {
    if h == Hand::Main {
        action::Hand::Main
    } else {
        action::Hand::Off
    }
}

pub(super) fn tick(game: &mut Game<'_>) {
    if !game.native_window() {
        return;
    }
    if !enabled(game) || game.player.is_none() {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.active = None;
            s.machine = Default::default();
            s.consume = Default::default();
            s.mining = Default::default();
            s.sound_cursor.reset();
            s.forced_stack = None;
            s.successful_use = None;
            s.mining_attempt = false;
            s.previous_swings = game.swings_started;
        });
        return;
    }
    let using = game.used_hand();
    let items = [game.held().cloned(), game.offhand.clone()];
    let use_down = game.native_mapping("key.use").is_some_and(|m| m.0);
    let attack_down = game.native_mapping("key.attack").is_some_and(|m| m.0);
    let speed = global_speed(game);
    let gain = sound_gain(game);

    let (horiz_speed, vy, on_ground, sprinting) = game.player.as_ref().map_or(
        (0.0_f32, 0.0_f32, true, false),
        |p| {
            let vx = p.velocity.x as f32;
            let vz = p.velocity.z as f32;
            (
                (vx * vx + vz * vz).sqrt(),
                p.velocity.y as f32,
                p.ground.on_ground,
                p.sprinting,
            )
        },
    );

    let mut queued_cues: Vec<(String, f32, f32)> = Vec::new();
    let mut foley_trigger: Option<(action::Operation, String, action::ItemKind, bool, i64)> = None;

    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        load(&mut s);
        if s.source.is_none() {
            return;
        }
        s.prev_walk_phase = s.walk_phase;
        s.prev_fall_tilt = s.fall_tilt;
        if on_ground && horiz_speed > 0.015 {
            let step_rate = if sprinting { 0.72 } else { 0.50 };
            s.walk_phase = (s.walk_phase + step_rate) % std::f32::consts::TAU;
        }
        let target_tilt = if !on_ground {
            (vy * -6.5).clamp(-4.5, 4.5)
        } else if !s.was_on_ground {
            3.2
        } else {
            0.0
        };
        s.fall_tilt += (target_tilt - s.fall_tilt) * 0.36;
        s.was_on_ground = on_ground;

        s.main_left = game.settings.main_hand_left;
        s.offhand_item = items[1].is_some();
        let mut input = action::Input {
            animation_speed: speed,
            use_down,
            mining: game.mining.is_some(),
            entity_target: game.pick_entity_hit().flatten().is_some(),
            block_target: game.pick().is_some(),
            inspect: std::mem::take(&mut s.inspect),
            ..Default::default()
        };
        let changed = game.swings_started != s.previous_swings;
        s.previous_swings = game.swings_started;
        let mining_attempt = std::mem::take(&mut s.mining_attempt);
        input.attack = (changed && attack_down && !input.mining && !mining_attempt)
            .then_some(hand(game.swing.attack_hand()));
        input.mining_trigger = mining_attempt || (changed && input.mining);
        let use_hand = hand(using.unwrap_or(Hand::Main));
        let input_driven = s
            .tuning
            .as_ref()
            .and_then(|t| {
                t.animation(
                    &s.last_items[use_hand.index()],
                    "useItem",
                    s.main_left != (use_hand == action::Hand::Off),
                )
            })
            .is_some_and(|e| e.trigger_on_input);
        input.use_trigger = s
            .successful_use
            .take()
            .or_else(|| (use_down && !s.use_down && input_driven).then_some(use_hand));
        s.use_down = use_down;
        for (i, stack) in items.iter().enumerate() {
            input.hands[i].kind = stack
                .as_ref()
                .map_or(action::ItemKind::Empty, |v| action::ItemKind::from_id(&v.item));
            input.hands[i].crossbow_charged = stack
                .as_ref()
                .and_then(|v| v.data())
                .is_some_and(|d| !d.charged.is_empty());
            let id = stack.as_ref().map_or("", |v| v.item.as_ref()).to_owned();
            if id != s.last_items[i] {
                input.hotbar_changed |= i == 0;
                input.equip = Some(action::EquipEvent {
                    hand: if i == 0 {
                        action::Hand::Main
                    } else {
                        action::Hand::Off
                    },
                    entering: !id.is_empty(),
                });
                s.last_items[i] = id;
            }
        }
        if let Some(h) = using {
            let i = usize::from(h == Hand::Off);
            if let Some(stack) = items[i].as_ref() {
                let owner = game.player_owner(Some(stack));
                let mut kind = input.hands[i].kind;
                if kind == action::ItemKind::Other {
                    let animation = game.item_use_state(stack).animation();
                    kind = match animation {
                        UseAnimation::Eat => action::ItemKind::Eat,
                        UseAnimation::Drink => action::ItemKind::Drink,
                        _ => kind,
                    };
                }
                input.using = Some(action::UseState {
                    hand: hand(h),
                    kind,
                    elapsed_ticks: owner.use_duration - owner.use_item_remaining_ticks - 1,
                    charge_duration_ticks: owner.crossbow_charge_duration as i32,
                    ..Default::default()
                });
            }
        }
        if let Some(tuning) = s.tuning.as_ref() {
            let h = input.attack.unwrap_or(action::Hand::Main);
            let left = s.main_left != (h == action::Hand::Off);
            if let Some(entry) = tuning.animation(&s.last_items[h.index()], "attack", left) {
                input.attack_options.custom_entry_present = true;
                input.attack_options.combo = if entry.variations.is_empty() {
                    entry.name.into_iter().collect()
                } else {
                    entry.variations
                };
                input.attack_options.critical_clip = entry.critical;
                input.attack_options.trigger_on_input = entry.trigger_on_input;
                input.attack_options.skip_blend_in = entry.skip_blend_in;
            }
        }
        input.has_bow_projectile_or_creative =
            game.creative || game.projectile_slot("minecraft:bow").is_some();
        input.bow_shot_configured = s.tuning.as_ref().is_some_and(|t| {
            s.last_items
                .iter()
                .enumerate()
                .any(|(i, id)| t.animation(id, "use_bow_shot", s.main_left != (i == 1)).is_some())
        });
        if let Some(p) = &s.active {
            input.playback_active = !p.stopping;
            input.playback_clip = Some(p.clip.name.clone());
            input.playback_hand = Some(p.hand);
        }

        let phase_request = phase_tick(&mut s, &mut input, &items, speed, attack_down);

        let mut machine = std::mem::take(&mut s.machine);
        let intent = machine.tick(&input, &Catalog { state: &s });
        s.machine = machine;
        let core_won = intent.is_some();
        if let Some(intent) = intent {
            match &intent.operation {
                action::Operation::Play(p) => {
                    if let Some(clip) = s.clips.get(&p.clip.name).cloned() {
                        s.status = format!("Playing {}", clip.name);
                        s.playback_id = s.playback_id.wrapping_add(1);
                        let playback_id = s.playback_id;
                        s.entry_time = p.start_time;
                        let id_hash = clip_hash(&clip.name);
                        if p.start_time == 0.0 {
                            s.sound_cursor.include_lead_in(id_hash, playback_id);
                        }
                        let has_initial_cue = clip
                            .sounds
                            .iter()
                            .any(|(t, set)| *t <= 0.08 && !set.is_empty());
                        let h_idx = p.hand.index();
                        foley_trigger = Some((
                            intent.operation.clone(),
                            s.last_items[h_idx].clone(),
                            input.hands[h_idx].kind,
                            has_initial_cue,
                            s.tick,
                        ));
                        let from = s.active.take().map(Box::new);
                        s.active = Some(Playback {
                            from,
                            out_weight: 1.,
                            previous_out_weight: 1.,
                            id: s.playback_id,
                            expression: p.start_time,
                            previous_expression: p.start_time,
                            return_fade: 0.28,
                            skip_tick: false,
                            clip,
                            hand: p.hand,
                            previous: p.start_time,
                            time: p.start_time,
                            multiplier: p.speed_multiplier,
                            looping: p.looping,
                            released: false,
                            hold: p.hold_on_last_frame,
                            fade: p.blend_seconds.unwrap_or(0.2).max(0.001),
                            stopping: false,
                            weight: if p.skip_blend_in { 1.0 } else { 0.0 },
                            previous_weight: if p.skip_blend_in { 1. } else { 0. },
                        });
                    }
                }
                action::Operation::Stop { hand, mode } => {
                    if let Some(p) = s.active.as_mut().filter(|p| p.hand == *hand) {
                        p.looping = false;
                        p.released = true;
                        p.hold = false;
                        if let action::StopMode::BlendOut(seconds) = *mode {
                            p.stopping = true;
                            p.return_fade = seconds.max(0.001);
                        }
                    }
                }
            }
        }
        let s = &mut *s;
        if !core_won
            && let Some((consume, request)) = phase_request
        {
            apply_phase(s, consume, &request, speed);
        }
        let entry_time = s.entry_time;
        if let Some(p) = s.active.as_mut() {
            p.advance(speed);
            if !p.stopping && gain > 0.001 {
                let id_hash = clip_hash(&p.clip.name);
                let pitch = (0.96 + 0.04 * speed.clamp(0.6, 1.8)).clamp(0.7, 1.5);
                for cue in s.sound_cursor.sounds(
                    &p.clip,
                    id_hash,
                    p.id,
                    entry_time,
                    p.time,
                ) {
                    queued_cues.push((cue, 0.72 * gain, pitch));
                }
            }
            if p.stopping && p.out_weight <= 0. {
                s.active = None;
                s.sound_cursor.reset();
            }
        } else {
            s.sound_cursor.reset();
        }
    });

    if let Some((op, item_id, kind, has_initial_cue, tick)) = foley_trigger {
        super::punchy_sound::play_transition_foley(
            game,
            &op,
            &item_id,
            kind,
            has_initial_cue,
            gain,
            tick,
        );
    }
    for (cue, vol, pitch) in queued_cues {
        super::punchy_sound::play_cue(game, &cue, vol, pitch);
    }
}

pub(super) fn trigger_inspect() {
    STATE.with(|s| s.borrow_mut().inspect = true);
}

pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_playing() || !enabled(game) {
        return;
    }
    if key == game.native_mod_key(ID, "inspect", "key.keyboard.f6") {
        trigger_inspect();
    }
    if key == game.native_mod_key(ID, "reload", "key.keyboard.f7") {
        STATE.with(|s| *s.borrow_mut() = State::default());
    }
}

pub(super) fn register_commands(game: &mut Game<'_>, commands: &mut Vec<mod_api::Command>) {
    if game.native_window() && game.native_on(ID) {
        commands.push(mod_api::Command::new("punchy"));
    }
}

pub(super) fn run_command(game: &mut Game<'_>, command: &str, ran: &mut bool) {
    let trimmed = command.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    let Some("punchy") = parts.next() else {
        return;
    };
    *ran = true;
    let vi = vietnamese();
    match parts.next().unwrap_or("inspect") {
        "reload" => {
            STATE.with(|s| *s.borrow_mut() = State::default());
            let msg = if vi {
                "§b[Punchy] Đã nạp lại 223 clip hoạt ảnh & âm thanh."
            } else {
                "§b[Punchy] Reloaded 223 animation clips & sound bank."
            };
            game.orbital_chat_line(horizon_client::text::Text::literal(msg));
        }
        "sound" => {
            let next = (sound_level_idx(game) + 1) % 4;
            game.native_set_setting(ID, "sound_level", &next.to_string());
            let label = sound_level_label(vi, next);
            let msg = if vi {
                format!("§b[Punchy] Âm thanh: {label}")
            } else {
                format!("§b[Punchy] Sound: {label}")
            };
            game.orbital_chat_line(horizon_client::text::Text::literal(msg));
        }
        _ => {
            trigger_inspect();
        }
    }
}

/// Authored `"camera"` bone pitch/yaw/roll + subtle landing/jump head follow.
pub(super) fn camera_shake(game: &Game<'_>, partial: f32, shake: &mut mod_api::Shake) {
    if !game.native_window()
        || !enabled(game)
        || !game.camera_type.is_first_person()
        || game.spectator()
    {
        return;
    }
    let scale = camera_motion_scale(game);
    if scale <= 0.001 {
        return;
    }
    let a = partial.clamp(0.0, 1.0);
    STATE.with(|cell| {
        let s = cell.borrow();
        let fall = s.prev_fall_tilt + (s.fall_tilt - s.prev_fall_tilt) * a;
        shake.pitch += fall * 0.22 * scale;
        let Some(p) = &s.active else {
            return;
        };
        let time = p.time_at(a);
        let expr = p.expression_at(a);
        let sample = p.clip.sample("camera", time, expr);
        let w = (p.previous_weight + (p.weight - p.previous_weight) * a).clamp(0.0, 1.0);
        let out_w =
            (p.previous_out_weight + (p.out_weight - p.previous_out_weight) * a).clamp(0.0, 1.0);
        let k = w * out_w * scale;
        shake.pitch += (sample.euler.x * 0.55).clamp(-10.0, 10.0) * k;
        shake.yaw += (sample.euler.y * 0.55).clamp(-10.0, 10.0) * k;
        shake.roll += (sample.euler.z * 0.65).clamp(-12.0, 12.0) * k;
    });
}

fn inspect_pill_rect([w, h]: [f32; 2]) -> [f32; 4] {
    let bw = 46.0_f32;
    let bh = 16.0_f32;
    let x0 = (w * 0.5 + 96.0).min(w - bw - 8.0);
    let y0 = (h - 23.0).max(8.0);
    [x0, y0, x0 + bw, y0 + bh]
}

/// Discreet touch `INSPECT` / `NGẮM` button next to the hotbar on iOS/Android touchscreens.
pub(super) fn gui_layer_post(game: &Game<'_>, layer: &str, batch: &mut HudBatch) {
    if layer != "minecraft:hotbar"
        || !game.native_window()
        || !enabled(game)
        || !touch_inspect_on(game)
        || !game.orbital_touch_ui()
        || game.ui.hide_gui
        || game.screen != Screen::Playing
    {
        return;
    }
    let [w, h] = game.native_size(batch);
    let [x0, y0, x1, y1] = inspect_pill_rect([w, h]);
    let active_inspect = STATE.with(|s| {
        s.borrow()
            .active
            .as_ref()
            .is_some_and(|p| !p.stopping && p.clip.name.contains("inspect"))
    });
    let bg = if active_inspect {
        rgba(38, 92, 138, 196)
    } else {
        rgba(16, 20, 28, 155)
    };
    let border = if active_inspect {
        rgba(120, 220, 255, 230)
    } else {
        rgba(220, 230, 245, 130)
    };
    let atlas = game.orbital_gui_atlas();
    let bw = x1 - x0;
    let bh = y1 - y0;
    batch.fill(atlas, x0, y0, bw, bh, bg);
    batch.fill(atlas, x0, y0, bw, 1.0, border);
    batch.fill(atlas, x0, y1 - 1.0, bw, 1.0, border);
    batch.fill(atlas, x0, y0 + 1.0, 1.0, bh - 2.0, border);
    batch.fill(atlas, x1 - 1.0, y0 + 1.0, 1.0, bh - 2.0, border);
    let label = if vietnamese() { "NGẮM" } else { "INSP" };
    let tw = HudBatch::text_width(atlas, label);
    let tx = (x0 + x1 - tw) * 0.5;
    let ty = y0 + (y1 - y0 - 8.0) * 0.5;
    batch.text(atlas, label, tx, ty, rgba(245, 250, 255, 235), true);
}

pub(super) fn hud_touch(game: &mut Game<'_>, [w, h]: [f32; 2], [x, y]: [f32; 2]) -> bool {
    if !enabled(game)
        || !touch_inspect_on(game)
        || !game.orbital_touch_ui()
        || game.screen != Screen::Playing
        || game.pause
        || game.ui.hide_gui
    {
        return false;
    }
    let [x0, y0, x1, y1] = inspect_pill_rect([w, h]);
    let pad = 4.0;
    if x >= x0 - pad && x <= x1 + pad && y >= y0 - pad && y <= y1 + pad {
        trigger_inspect();
        return true;
    }
    false
}

const ARM_SETTINGS: [(&str, &str, &str, f32, f32, f32, f32); 5] = [
    ("arm_length", "Arm length", "Độ dài tay", 1.5, 0.25, 1.0, 3.0),
    ("arm_scale", "Arm size", "Cỡ cánh tay", 0.809, 0.05, 0.5, 1.2),
    ("arm_x", "Arm X", "Vị trí tay X", 0.06, 0.02, -0.3, 0.3),
    ("arm_y", "Arm Y", "Vị trí tay Y", -0.049, 0.05, -0.5, 0.5),
    ("arm_z", "Arm Z", "Vị trí tay Z", -0.537, 0.1, -1.0, 0.5),
];

fn arm_number(game: &Game<'_>, key: &str, default: f32) -> f32 {
    game.native_setting(ID, key)
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

fn sound_level_label(vi: bool, idx: u8) -> &'static str {
    const EN: [&str; 4] = ["OFF", "Soft (55%)", "Normal (100%)", "Loud (135%)"];
    const VI: [&str; 4] = ["TẮT", "Nhẹ (55%)", "Chuẩn (100%)", "Mạnh (135%)"];
    if vi {
        VI[usize::from(idx.min(3))]
    } else {
        EN[usize::from(idx.min(3))]
    }
}

fn camera_level_label(vi: bool, idx: u8) -> &'static str {
    const EN: [&str; 4] = ["OFF", "Subtle (35%)", "Balanced (65%)", "Full (100%)"];
    const VI: [&str; 4] = ["TẮT", "Nhẹ (35%)", "Vừa (65%)", "Đầy đủ (100%)"];
    if vi {
        VI[usize::from(idx.min(3))]
    } else {
        EN[usize::from(idx.min(3))]
    }
}

pub(super) fn settings(game: &Game<'_>, buttons: &mut Vec<String>) {
    let vi = vietnamese();
    let on = enabled(game);
    let (yes, no) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    if vi {
        buttons.push(format!("Punchy 3.1b: {}", if on { yes } else { no }));
        buttons.push(format!(
            "Âm thanh & Foley: {}",
            sound_level_label(true, sound_level_idx(game))
        ));
        buttons.push(format!(
            "Chuyển động camera: {}",
            camera_level_label(true, camera_motion_idx(game))
        ));
        buttons.push(format!(
            "Nút NGẮM trên cảm ứng: {}",
            if touch_inspect_on(game) { yes } else { no }
        ));
        buttons.push(format!("Tốc độ hoạt ảnh: {:.1}x", global_speed(game)));
        buttons.push("Ngắm vật phẩm ngay (Inspect)".into());
        buttons.push("Nạp lại dữ liệu hoạt ảnh".into());
        buttons.push(format!(
            "Dáng cầm tay: {}",
            if game.native_setting(ID, "hand_poses").as_deref() == Some("horizon") {
                "Horizon"
            } else {
                "Punchy"
            }
        ));
    } else {
        buttons.push(format!("Punchy 3.1b: {}", if on { yes } else { no }));
        buttons.push(format!(
            "Sounds & Foley: {}",
            sound_level_label(false, sound_level_idx(game))
        ));
        buttons.push(format!(
            "Camera motion: {}",
            camera_level_label(false, camera_motion_idx(game))
        ));
        buttons.push(format!(
            "Touch Inspect button: {}",
            if touch_inspect_on(game) { yes } else { no }
        ));
        buttons.push(format!("Animation speed: {:.1}x", global_speed(game)));
        buttons.push("Trigger Inspect now".into());
        buttons.push("Reload animations".into());
        buttons.push(format!(
            "Hand poses: {}",
            if game.native_setting(ID, "hand_poses").as_deref() == Some("horizon") {
                "Horizon"
            } else {
                "Punchy"
            }
        ));
    }
    for (key, en_label, vi_label, default, ..) in ARM_SETTINGS {
        let label = if vi { vi_label } else { en_label };
        buttons.push(format!("{label}: {:.3}", arm_number(game, key, default)));
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        load(&mut s);
        buttons.push(s.error.clone().unwrap_or_else(|| s.status.clone()));
    });
}

pub(super) fn click(game: &Game<'_>, button: usize) {
    match button {
        0 => game.native_set_setting(ID, "enabled", if enabled(game) { "false" } else { "true" }),
        1 => {
            let next = (sound_level_idx(game) + 1) % 4;
            game.native_set_setting(ID, "sound_level", &next.to_string());
        }
        2 => {
            let next = (camera_motion_idx(game) + 1) % 4;
            game.native_set_setting(ID, "camera_motion", &next.to_string());
        }
        3 => game.native_set_setting(
            ID,
            "touch_inspect",
            if touch_inspect_on(game) {
                "false"
            } else {
                "true"
            },
        ),
        4 => {
            let speed = global_speed(game);
            let next = if speed >= 2.95 { 0.5 } else { speed + 0.25 };
            game.native_set_setting(ID, "speed", &format!("{next:.2}"));
        }
        5 => trigger_inspect(),
        6 => STATE.with(|s| *s.borrow_mut() = State::default()),
        7 => game.native_set_setting(
            ID,
            "hand_poses",
            if game.native_setting(ID, "hand_poses").as_deref() == Some("horizon") {
                "punchy"
            } else {
                "horizon"
            },
        ),
        8..=12 => {
            let (key, _, _, default, step, min, max) = ARM_SETTINGS[button - 8];
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.3}"));
        }
        _ => {}
    }
}

fn bone_delta(s: &State, name: &str, alpha: f32) -> Mat4 {
    let Some(p) = &s.active else {
        return Mat4::IDENTITY;
    };
    let Some(base) = s.source.as_ref().and_then(|r| r.bones.get(name)) else {
        return Mat4::IDENTITY;
    };
    let time = p.time_at(alpha);
    let expression = p.expression_at(alpha);
    let sample = p.clip.sample(name, time, expression);
    let weight = p.previous_weight + (p.weight - p.previous_weight) * alpha;
    let sample = Pose::default().blend(sample, weight);
    let mut rest = base.matrix();
    rest.w_axis = (base.position / 16.).extend(1.);
    let posed = if p.clip.effect_active("use_keyframes_v2", time) {
        let rot = base.rotation + sample.euler;
        Mat4::from_scale_rotation_translation(
            sample.scale,
            Quat::from_euler(
                EulerRot::ZYX,
                rot.z.to_radians(),
                rot.y.to_radians(),
                rot.x.to_radians(),
            ),
            (base.position + sample.position) / 16.,
        )
    } else {
        rest * sample.matrix()
    };
    posed * rest.inverse()
}

fn locomotion_delta(s: &State, left: bool, alpha: f32) -> Mat4 {
    let phase = s.prev_walk_phase + (s.walk_phase - s.prev_walk_phase) * alpha;
    let fall = s.prev_fall_tilt + (s.fall_tilt - s.prev_fall_tilt) * alpha;
    let side = if left { -1.0 } else { 1.0 };
    let bob_y = (phase * 2.0).cos() * 0.0055 - fall * 0.004;
    let bob_x = phase.sin() * 0.0065 * side;
    let roll = (phase.sin() * 0.012 * side + fall * 0.006 * side).clamp(-0.08, 0.08);
    Mat4::from_translation(Vec3::new(bob_x, bob_y, 0.0)) * Mat4::from_rotation_z(roll)
}

fn hand_delta(s: &State, left: bool, alpha: f32) -> Mat4 {
    let loco = locomotion_delta(s, left, alpha);
    let Some(p) = &s.active else {
        return loco;
    };
    let active_left = s.main_left != (p.hand == action::Hand::Off);
    if left != active_left
        && !punchy_engine::policy::dual_handed(&p.clip, p.time, s.offhand_item, s.offhand_item)
    {
        return loco;
    }
    let side = if left { "left" } else { "right" };
    let flip = Mat4::from_scale(Vec3::new(-1., -1., 1.));
    loco * flip
        * bone_delta(s, "camera", alpha)
        * bone_delta(s, "body", alpha)
        * bone_delta(s, &format!("{side}_arm"), alpha)
        * flip
}

pub(super) fn arms(game: &mut Game<'_>, alpha: f64, out: &mut Vec<Vertex>) {
    if !enabled(game)
        || game.spectator()
        || game.ui.hide_gui
        || game.sleeping.is_some()
        || !game.camera_type.is_first_person()
        || game.own_invisible()
        || game
            .player
            .as_ref()
            .is_none_or(|p| p.health.dead_or_dying())
        || game.screen == Screen::Dead
    {
        return;
    }
    let items = rendered_items(game);
    if items.iter().flatten().any(|s| maps::map_id(s).is_some()) {
        return;
    }
    let shown = game.hands_shown();
    let a = alpha as f32;
    let eye = game.eye_position().unwrap_or_default();
    let light = game.world.light(
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
    let world = game.sway.to_world(a, &game.view);
    STATE.with(|cell| {
        let s = cell.borrow();
        if s.source.is_none() {
            return;
        }
        for (i, item) in items.iter().enumerate() {
            let dual = s.active.as_ref().is_some_and(|p| {
                punchy_engine::policy::dual_handed(&p.clip, p.time, s.offhand_item, s.offhand_item)
            });
            let hidden = i == 1
                && s.active.as_ref().is_some_and(|p| {
                    punchy_engine::policy::hide_empty_offhand(&p.clip, p.time, s.offhand_item)
                });
            if hidden {
                continue;
            }
            if (!shown[i] && !dual) || (item.is_none() && (i == 0 || !dual)) {
                continue;
            }
            let left = game.settings.main_hand_left != (i == 1);
            let m = world * arm_pose(left, 0., 0.);
            game.first_person_arm(left, m, packed, a, out);
        }
    });
}

pub(super) fn begin(game: &mut Game<'_>, alpha: f64) {
    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.enabled = enabled(game) && game.native_window();
        s.render_alpha = (alpha as f32).clamp(0., 1.);
        s.main_left = game.settings.main_hand_left;
        let deltas = [
            hand_delta(&s, false, s.render_alpha),
            hand_delta(&s, true, s.render_alpha),
        ];
        let active = if let Some(p) = &s.active {
            let left = s.main_left != (p.hand == action::Hand::Off);
            let dual = punchy_engine::policy::dual_handed(
                &p.clip,
                p.time,
                s.offhand_item,
                s.offhand_item,
            );
            [!left || dual, left || dual]
        } else {
            [false, false]
        };
        let mut authored = [None, None];
        if s.enabled
            && game.native_setting(ID, "hand_poses").as_deref() != Some("horizon")
            && let (Some(source), Some(tuning)) = (&s.source, &s.tuning)
            && let Ok(skeleton) = punchy_engine::skeleton::Skeleton::new(&source.bones)
        {
            let arm_settings: Vec<f32> = ARM_SETTINGS
                .iter()
                .map(|(key, _, _, default, ..)| arm_number(game, key, *default))
                .collect();
            for left in [false, true] {
                let i = usize::from(left);
                let h = usize::from(s.main_left != left);
                let id = &s.last_items[h];
                let owns = s.active.as_ref().is_some_and(|p| {
                    (s.main_left != (p.hand == action::Hand::Off)) == left
                        || punchy_engine::policy::dual_handed(
                            &p.clip,
                            p.time,
                            s.offhand_item,
                            s.offhand_item,
                        )
                });
                let animation = s.active.as_ref().map(|p| {
                    let t = p.time_at(s.render_alpha);
                    (&*p.clip, t, p.expression_at(s.render_alpha))
                });
                let weight = s.active.as_ref().map_or(1., |p| {
                    p.previous_weight + (p.weight - p.previous_weight) * s.render_alpha
                });
                let mut arm = punchy_engine::tuning::Transform::default();
                arm.scale = arm_settings[1];
                arm.offset = [
                    arm_settings[2] * if left { -1. } else { 1. },
                    arm_settings[3],
                    arm_settings[4],
                ];
                arm.pivot[1] = arm_settings[0] - 1.;
                let item = tuning.item_transform(id, left).unwrap_or_default();
                let suppress_tuning = animation.is_some_and(|(c, t, _)| {
                    c.effect_active("disable_arm_tuning", t)
                        || (c.effect_active("use_keyframes_v2", t)
                            && !c.effect_active("keep_arm_tuning", t))
                });
                let factor = if owns && suppress_tuning {
                    1. - weight
                } else {
                    1.
                };
                let frame = s.active.as_ref().map_or_else(
                    || punchy_engine::attachments::sample_frame(&skeleton, left, None, 1., true),
                    |p| p.frame(&skeleton, left, s.main_left, s.offhand_item, s.render_alpha),
                );
                let mut pose = punchy_engine::attachments::attach(
                    frame,
                    left,
                    &arm,
                    &item,
                    factor,
                    if owns { 1. - weight } else { 1. },
                    id.ends_with(":chest")
                        || id.ends_with(":piston")
                        || id.ends_with(":sticky_piston"),
                );
                let loco = locomotion_delta(&s, left, s.render_alpha);
                pose.item = loco * pose.item;
                pose.arm = loco * pose.arm;
                let slim = game.player_model.as_ref().is_some_and(|p| p.slim);
                if let Some(model) = game.res.player_arm(slim, left).as_ref() {
                    let base = Mat4::from_translation(
                        Vec3::new(model.pose[0], model.pose[1], model.pose[2]) / 16.,
                    ) * Mat4::from_rotation_z(if left { -0.1 } else { 0.1 });
                    pose.arm *= base.inverse();
                    authored[i] = Some(pose);
                }
            }
        }
        s.render_count = s.render_count.saturating_add(1);
        punchy_engine::horizon_pose::set_frame(punchy_engine::horizon_pose::Frame {
            authored,
            enabled: s.enabled,
            deltas,
            active,
        });
    });
}

pub(super) fn ready(game: &Game<'_>) -> bool {
    enabled(game) && STATE.with(|cell| cell.borrow().source.is_some())
}

pub(super) fn item_pose(
    left: bool,
    height: f32,
    attack: f32,
    pose: horizon_client::first_person::ItemPose,
) -> Mat4 {
    if let Some(pose) = punchy_engine::horizon_pose::authored(left) {
        return pose.item;
    }
    let swing = if punchy_engine::horizon_pose::suppress_swing(left) {
        0.
    } else {
        attack
    };
    punchy_engine::horizon_pose::transform(
        left,
        horizon_client::first_person::item_pose(left, height, swing, pose),
    )
}

pub(super) fn arm_pose(left: bool, height: f32, attack: f32) -> Mat4 {
    if let Some(pose) = punchy_engine::horizon_pose::authored(left) {
        return pose.arm;
    }
    let swing = if punchy_engine::horizon_pose::suppress_swing(left) {
        0.
    } else {
        attack
    };
    punchy_engine::horizon_pose::transform(
        left,
        horizon_client::first_person::player_arm_pose(left, height, swing),
    )
}

pub(super) fn authored(left: bool) -> bool {
    punchy_engine::horizon_pose::authored(left).is_some()
}

pub(super) fn used(game: &Game<'_>, used_hand: Hand, success: bool) {
    if success && game.native_window() && enabled(game) {
        STATE.with(|s| s.borrow_mut().successful_use = Some(hand(used_hand)));
    }
}

fn phase_hand(hand: action::Hand) -> phases::Hand {
    if hand == action::Hand::Main {
        phases::Hand::Main
    } else {
        phases::Hand::Off
    }
}

fn action_hand(hand: phases::Hand) -> action::Hand {
    if hand == phases::Hand::Main {
        action::Hand::Main
    } else {
        action::Hand::Off
    }
}

fn phase_playback(s: &State) -> phases::Playback {
    s.active
        .as_ref()
        .map_or_else(Default::default, |p| phases::Playback {
            clip: Some(p.clip.name.clone()),
            id: p.id,
            playing: !p.stopping,
            blending: p.stopping || p.weight < 1.,
            time: p.time,
            expression_time: p.expression,
            ..Default::default()
        })
}

fn phase_selection(
    s: &State,
    item: &str,
    kind: &str,
    hand: action::Hand,
    speed: f32,
) -> Option<phases::Selection> {
    let entry =
        s.tuning
            .as_ref()?
            .animation(item, kind, s.main_left != (hand == action::Hand::Off))?;
    let resolve = |name: &str| {
        let (_, clip) = entry.resolve(name, &s.clips)?;
        Some(phases::ClipSpec {
            name: clip.name.clone(),
            length: clip.length,
            speed_multiplier: punchy_engine::playback::manager_multiplier(&clip.name, speed, false),
            hold: clip.hold_on_last_frame,
        })
    };
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    item.hash(&mut hash);
    kind.hash(&mut hash);
    entry.raw.to_string().hash(&mut hash);
    Some(phases::Selection {
        entry_id: hash.finish(),
        start: resolve(entry.start.as_deref()?)?,
        looping: resolve(entry.looping.as_deref()?)?,
        end: resolve(entry.end.as_deref()?)?,
        skip_blend_in: entry.skip_blend_in,
        skip_blend_out: entry.skip_blend_out,
        stop_immediate: entry.stop_immediate,
    })
}

fn stack_token(s: &mut State, stack: Option<&ItemStack>, mining: bool) -> u64 {
    let Some(stack) = stack else {
        return 0;
    };
    let mut key = stack.clone();
    key.count = 1;
    if mining {
        key.damage = 0;
        if let Some(extra) = key.extra.as_mut() {
            extra.enchantments.clear();
            extra.other.retain(|(id, _)| id.starts_with("minecraft:"));
        }
    }
    if let Some(index) = s.stack_keys.iter().position(|k| *k == key) {
        return index as u64 + 1;
    }
    s.stack_keys.push(key);
    s.stack_keys.len() as u64
}

fn phase_effects(s: &mut State, effects: Vec<phases::Effect>) {
    for effect in effects {
        match effect {
            phases::Effect::ClearUseTracker => s.successful_use = None,
            phases::Effect::SetForcedStack { hand, token } => {
                s.forced_stack = token
                    .checked_sub(1)
                    .and_then(|i| s.stack_keys.get(i as usize))
                    .cloned()
                    .map(|v| (action_hand(hand).index(), v));
            }
            phases::Effect::ClearForcedStack => s.forced_stack = None,
            phases::Effect::ResetPoseImmediate => s.active = None,
            phases::Effect::SetLooping(value) => {
                if let Some(p) = &mut s.active {
                    p.looping = value;
                    p.released = !value;
                }
            }
            phases::Effect::SetSpeedMultiplier(value) => {
                if let Some(p) = &mut s.active {
                    p.multiplier = value;
                }
            }
            phases::Effect::SetBlendOutDurationNext(value) => {
                if let Some(p) = &mut s.active {
                    p.return_fade = value;
                }
            }
            _ => {}
        }
    }
}

fn phase_tick(
    s: &mut State,
    input: &mut action::Input,
    items: &[Option<ItemStack>; 2],
    speed: f32,
    attack_down: bool,
) -> Option<(bool, phases::Request)> {
    s.tick += 1;
    let playback = phase_playback(s);
    let mining_selection =
        phase_selection(s, &s.last_items[0], "mining", action::Hand::Main, speed);
    let mining_stack = stack_token(s, items[0].as_ref(), true);
    let mining = s.mining.tick(&phases::MiningInput {
        tick: s.tick,
        raw_mining: input.mining,
        triggered: input.mining_trigger,
        attack_down,
        aiming_trackable_block: input.block_target,
        stack: mining_stack,
        selection: mining_selection.clone(),
        playback: playback.clone(),
        ..Default::default()
    });
    let using = input.using;
    if let Some(u) = using {
        s.consume_hand = u.hand;
    }
    let h = s.consume_hand.index();
    let kind = using.map(|u| u.kind);
    let consume_kind = match kind {
        Some(action::ItemKind::Eat) => Some("eating"),
        Some(action::ItemKind::Drink) => Some("drinking"),
        _ => None,
    };
    let selection = consume_kind
        .and_then(|kind| phase_selection(s, &s.last_items[h], kind, s.consume_hand, speed));
    let tokens = [
        stack_token(s, items[0].as_ref(), false),
        stack_token(s, items[1].as_ref(), false),
    ];
    let consume = s.consume.tick(&phases::ConsumeInput {
        use_down: input.use_down,
        using_item: using.is_some(),
        using_consume: consume_kind.is_some(),
        hand: phase_hand(s.consume_hand),
        using_stack: tokens[h],
        current_hand_stack: tokens[h],
        opposite_hand_stack: tokens[1 - h],
        animation_speed: speed,
        selection: selection.clone().map(phases::ConsumeSelection::Phases),
        playback: playback.clone(),
        ..Default::default()
    });
    if selection.is_some() {
        input.using = None;
        input.use_trigger = None;
    }
    if mining_selection.is_some() {
        input.mining_trigger = false;
        input.mining = false;
    }
    if s.consume.equip_blocked() {
        input.equip = None;
    }
    phase_effects(s, mining.effects);
    phase_effects(s, consume.effects);
    let request = consume
        .request
        .filter(|r| r.may_apply(&playback))
        .map(|r| (true, r))
        .or_else(|| {
            mining
                .request
                .filter(|r| r.may_apply(&playback))
                .map(|r| (false, r))
        });
    input.external_priority = request.as_ref().map(|(_, r)| r.priority);
    request
}

fn apply_phase(s: &mut State, consume: bool, request: &phases::Request, speed: f32) {
    let mut consume_tick = false;
    let play = match &request.command {
        phases::Command::Play(p) => Some(p.clone()),
        phases::Command::Handoff {
            clip,
            hand,
            speed_multiplier,
            tick_seconds,
            blend_seconds,
            fallback,
        } => {
            let playback = phase_playback(s);
            let Some(target) = s.clips.get(&clip.name) else {
                return;
            };
            let source_length = s.active.as_ref().map_or(0., |p| p.clip.length);
            let source_delta = s.active.as_ref().map_or(0., |p| {
                tick_seconds
                    * punchy_engine::playback::rate(&p.clip, p.time, speed, p.multiplier, 1.)
            });
            match phases::exact_handoff(
                &playback,
                source_length,
                source_delta,
                clip.length,
                *tick_seconds,
                *blend_seconds,
                |seconds| {
                    seconds
                        * punchy_engine::playback::rate(target, 0., speed, *speed_multiplier, 1.)
                },
            ) {
                phases::HandoffDecision::Wait => return,
                phases::HandoffDecision::Fallback => Some(fallback.clone()),
                phases::HandoffDecision::Start {
                    time,
                    expression_time,
                    consumes_tick,
                } => {
                    consume_tick = consumes_tick;
                    let mut p = fallback.clone();
                    p.clip = clip.clone();
                    p.hand = *hand;
                    p.looping = true;
                    p.hold = false;
                    p.speed_multiplier = *speed_multiplier;
                    p.blend_seconds = *blend_seconds;
                    p.start_time = time;
                    p.expression_time = expression_time;
                    p.stop_after_current = false;
                    Some(p)
                }
            }
        }
        phases::Command::FinishCurrent { release_hold } => {
            if let Some(p) = &mut s.active {
                p.looping = false;
                p.released = true;
                if *release_hold {
                    p.hold = false;
                }
            }
            None
        }
        phases::Command::StopImmediate { blend_seconds } => {
            if let Some(p) = &mut s.active {
                p.stopping = true;
                p.return_fade = blend_seconds.max(0.001);
            }
            None
        }
    };
    if let Some(play) = play {
        let Some(clip) = s.clips.get(&play.clip.name).cloned() else {
            return;
        };
        s.playback_id = s.playback_id.wrapping_add(1);
        s.entry_time = play.start_time;
        if play.start_time == 0.0 {
            s.sound_cursor
                .include_lead_in(clip_hash(&clip.name), s.playback_id);
        }
        let from = s.active.take().map(Box::new);
        s.active = Some(Playback {
            from,
            out_weight: 1.,
            previous_out_weight: 1.,
            id: s.playback_id,
            clip,
            hand: action_hand(play.hand),
            previous: play.start_time,
            time: play.start_time,
            expression: play.expression_time,
            previous_expression: play.expression_time,
            multiplier: play.speed_multiplier,
            looping: play.looping,
            released: play.stop_after_current,
            hold: play.hold,
            fade: play.blend_seconds.max(0.001),
            return_fade: play.return_blend_seconds.unwrap_or(0.28),
            skip_tick: consume_tick,
            stopping: false,
            weight: if play.blend_seconds <= 0. { 1. } else { 0. },
            previous_weight: if play.blend_seconds <= 0. { 1. } else { 0. },
        });
        let playback = phase_playback(s);
        if consume {
            s.consume.commit(request, &playback);
        } else {
            s.mining.commit(request, &playback, s.tick);
        }
    }
}

pub(super) fn rendered_items(game: &Game<'_>) -> [Option<ItemStack>; 2] {
    let mut items = game.visible_hand_items();
    STATE.with(|s| {
        if let Some((hand, stack)) = &s.borrow().forced_stack {
            items[*hand] = Some(stack.clone());
        }
    });
    items
}

pub(super) fn mining_attempt(game: &Game<'_>) {
    if game.native_window() && enabled(game) && !game.spectator() {
        STATE.with(|s| s.borrow_mut().mining_attempt = true);
    }
}
