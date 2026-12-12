// Horizon glue. This is an integration preview, not complete Punchy renderer parity.
use super::*;
use glam::{EulerRot, Mat4, Quat, Vec3};
use punchy_engine::player::Playback;
use punchy_engine::{Clip, Pose, actions as action, phases, resources};
use std::{cell::RefCell, collections::BTreeMap, sync::Arc};

pub(super) const ID: &str = "punchy";
pub(super) const TITLE: &str = "Punchy Rust 3.1b — preview";
thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
#[derive(Default)]
struct State {
    attempted: bool,
    source: Option<resources::Resources>,
    clips: BTreeMap<String, Arc<Clip>>,
    machine: action::ActionMachine,
    consume: phases::ConsumeController,
    mining: phases::MiningController,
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
            state.status = format!("{} clips loaded", clips.len());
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
fn enabled(game: &Game<'_>) -> bool {
    game.native_on(ID) && game.native_setting(ID, "enabled").as_deref() != Some("false")
}
fn global_speed(game: &Game<'_>) -> f32 {
    game.native_setting(ID, "speed")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|s| s.is_finite())
        .unwrap_or(5.5)
        .clamp(0.5, 5.5)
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
            s.forced_stack = None;
            s.successful_use = None;
            s.mining_attempt = false;
            s.previous_swings = game.swings_started;
        });
        return;
    }
    let using = game.used_hand();
    let items = [game.held().cloned(), game.offhand.clone()];
    // A mouse or key held.
    let use_down = game.native_mapping("key.use").is_some_and(|m| m.0);
    let attack_down = game.native_mapping("key.attack").is_some_and(|m| m.0);
    let speed = global_speed(game);
    STATE.with(|cell| {
        let mut s=cell.borrow_mut();load(&mut s);
        if s.source.is_none() {return;}
        s.main_left=game.settings.main_hand_left;
        s.offhand_item=items[1].is_some();
        let mut input=action::Input { animation_speed:speed, use_down,
            mining:game.mining.is_some(),
            entity_target:game.pick_entity_hit().flatten().is_some(),
            block_target:game.pick().is_some(),
            inspect:std::mem::take(&mut s.inspect),
            ..Default::default() };
        let changed=game.swings_started!=s.previous_swings;
        s.previous_swings=game.swings_started;
        let mining_attempt=std::mem::take(&mut s.mining_attempt);
        input.attack=(changed && attack_down && !input.mining && !mining_attempt).then_some(hand(game.swing.attack_hand()));
        input.mining_trigger=mining_attempt || changed && input.mining;
        let use_hand=hand(using.unwrap_or(Hand::Main));
        let input_driven=s.tuning.as_ref().and_then(|t|t.animation(&s.last_items[use_hand.index()],"useItem",s.main_left!=(use_hand==action::Hand::Off))).is_some_and(|e|e.trigger_on_input);
        input.use_trigger=s.successful_use.take().or_else(|| (use_down && !s.use_down && input_driven).then_some(use_hand));
        s.use_down=use_down;
        for (i,stack) in items.iter().enumerate() {
            input.hands[i].kind=stack.as_ref().map_or(action::ItemKind::Empty,|v|action::ItemKind::from_id(&v.item));
            input.hands[i].crossbow_charged=stack.as_ref().and_then(|v|v.data()).is_some_and(|d|!d.charged.is_empty());
            let id=stack.as_ref().map_or("",|v|v.item.as_ref()).to_owned();
            if id!=s.last_items[i] {
                input.hotbar_changed|=i==0;
                input.equip=Some(action::EquipEvent {hand:if i==0 {action::Hand::Main}else{action::Hand::Off},entering:!id.is_empty()});
                s.last_items[i]=id;
            }
        }
        if let Some(h)=using {
            let i=usize::from(h==Hand::Off);
            if let Some(stack)=items[i].as_ref() {
                let owner=game.player_owner(Some(stack));
                let mut kind=input.hands[i].kind;
                if kind==action::ItemKind::Other {
                    let components=game.pack.item_renderer.models.components(&horizon_client::item_render::stack_view(stack));
                    let mut animation=components.get("minecraft:consumable").map_or(horizon_world::consumable::UseAnimation::None,horizon_client::first_person::consumable_animation);
                    game.native_use_animation(stack,&mut animation);
                    kind=match animation {horizon_world::consumable::UseAnimation::Eat=>action::ItemKind::Eat,
                        horizon_world::consumable::UseAnimation::Drink=>action::ItemKind::Drink,_=>kind};
                }
                input.using=Some(action::UseState {hand:hand(h),kind,
                    elapsed_ticks:owner.use_duration-owner.use_item_remaining_ticks-1,
                    charge_duration_ticks:owner.crossbow_charge_duration as i32,..Default::default()});
            }
        }
        if let Some(tuning)=s.tuning.as_ref() {
            let h=input.attack.unwrap_or(action::Hand::Main);
            let left=s.main_left!=(h==action::Hand::Off);
            if let Some(entry)=tuning.animation(&s.last_items[h.index()],"attack",left) {
                input.attack_options.custom_entry_present=true;
                input.attack_options.combo=if entry.variations.is_empty(){entry.name.into_iter().collect()}else{entry.variations};
                input.attack_options.critical_clip=entry.critical;
                input.attack_options.trigger_on_input=entry.trigger_on_input;
                input.attack_options.skip_blend_in=entry.skip_blend_in;
            }
        }
        input.has_bow_projectile_or_creative=game.creative || game.projectile_slot("minecraft:bow").is_some();
        input.bow_shot_configured=s.tuning.as_ref().is_some_and(|t|s.last_items.iter().enumerate().any(|(i,id)|t.animation(id,"use_bow_shot",s.main_left!=(i==1)).is_some()));
        if let Some(p)=&s.active {
            input.playback_active=!p.stopping;
            input.playback_clip=Some(p.clip.name.clone());input.playback_hand=Some(p.hand);
        }

        let phase_request = phase_tick(&mut s, &mut input, &items, speed, attack_down);

        // Split ownership to let the catalog borrow clip data during arbitration.
        let mut machine=std::mem::take(&mut s.machine);
        let intent=machine.tick(&input,&Catalog{state:&s});s.machine=machine;
        let core_won = intent.is_some();
        if let Some(intent)=intent {
            match intent.operation {
                action::Operation::Play(p) => {
                    if let Some(clip)=s.clips.get(&p.clip.name).cloned() {

                        s.status=format!("Playing {}",clip.name);
                        s.playback_id=s.playback_id.wrapping_add(1);
                        let from=s.active.take().map(Box::new);
                        s.active=Some(Playback{from,out_weight:1.,previous_out_weight:1.,id:s.playback_id,expression:p.start_time,previous_expression:p.start_time,return_fade:0.28,skip_tick:false,clip,hand:p.hand,previous:p.start_time,time:p.start_time,
                            multiplier:p.speed_multiplier,looping:p.looping,released:false,hold:p.hold_on_last_frame,
                            fade:p.blend_seconds.unwrap_or(0.2).max(0.001),stopping:false,
                            weight:if p.skip_blend_in {1.0}else{0.0},previous_weight:if p.skip_blend_in {1.}else{0.}});
                    }
                }
                action::Operation::Stop{hand,mode} => {
                    if let Some(p)=s.active.as_mut().filter(|p|p.hand==hand) {
                        p.looping=false;p.released=true;p.hold=false;
                        if let action::StopMode::BlendOut(seconds)=mode {p.stopping=true;p.return_fade=seconds.max(0.001);}
                    }
                }
            }
        }
        if !core_won {
            if let Some((consume, request)) = phase_request { apply_phase(&mut s, consume, &request, speed); }
        }
        if let Some(p)=s.active.as_mut() {
            p.advance(speed);
            if p.stopping && p.out_weight<=0. {s.active=None;}
        }
        if let Some(path)=std::env::var_os("PUNCHY_DIAGNOSTICS") {
            let value=serde_json::json!({"loaded":s.source.is_some(),"resource_source":"embedded","clips":s.clips.len(),"error":s.error,
                "active":s.active.as_ref().map(|p|serde_json::json!({"name":p.clip.name,"time":p.time,"weight":p.weight,"speed":punchy_engine::playback::rate(&p.clip,p.time,speed,p.multiplier,1.)})),
                "swings":s.previous_swings,"mining":input.mining,"consume_phase":format!("{:?}",s.consume.phase()),"mining_phase":format!("{:?}",s.mining.phase())});
            if let Ok(bytes)=serde_json::to_vec_pretty(&value) {let _=std::fs::write(path,bytes);}
        }
    });
}

pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_playing() || !enabled(game) {
        return;
    }
    if key == game.native_mod_key(ID, "inspect", "key.keyboard.f6") {
        STATE.with(|s| s.borrow_mut().inspect = true);
    }
    if key == game.native_mod_key(ID, "reload", "key.keyboard.f7") {
        STATE.with(|s| *s.borrow_mut() = State::default());
    }
}
/// Every hand is drawn as one holding a sword, tuned from Options > Mods > Punchy: key, label,
/// default, step a click adds, lowest and highest (past the highest it starts over at the lowest).
// Horizon PE: whether Punchy's authored arm pose is applied to the game's hands. Off: the
// game draws its own hands and items, and an authored pose at a hand-picked arm size drew the
// arm at the wrong scale (a sword filling half the screen, then no arm at all). The pose code
// stays compiled and reachable from PunchyStudio, so turning this on restores it.
const AUTHORED_POSES: bool = false;

const ARM_SETTINGS: [(&str, &str, f32, f32, f32, f32); 5] = [
    ("arm_length", "Arm length", 1.5, 0.25, 1.0, 3.0),
    ("arm_scale", "Arm size", 0.809, 0.05, 0.5, 1.2),
    ("arm_x", "Arm X", 0.06, 0.02, -0.3, 0.3),
    ("arm_y", "Arm Y", -0.049, 0.05, -0.5, 0.5),
    ("arm_z", "Arm Z", -0.537, 0.1, -1.0, 0.5),
];

fn arm_number(game: &Game<'_>, key: &str, default: f32) -> f32 {
    game.native_setting(ID, key)
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

pub(super) fn settings(game: &Game<'_>, buttons: &mut Vec<String>) {
    let on = enabled(game);
    buttons.push(format!("Punchy preview: {}", if on { "ON" } else { "OFF" }));
    buttons.push(format!("Animation speed: {:.1}", global_speed(game)));
    buttons.push("Reload animations".into());
    buttons.push(format!(
        "Hand poses: {}",
        if punchy_hands(game) { "Punchy" } else { "Horizon" }
    ));
    // Horizon PE: a hinted label is a slider on the page (`native_compat::old_button`): the
    // key, its range and step, then how the value prints. The drag writes the mod's own key.
    let slider = |buttons: &mut Vec<String>,
                  (key, label, default, step, min, max): (&str, &str, f32, f32, f32, f32),
                  decimals: usize| {
        let value = arm_number(game, key, default);
        let shown = match decimals {
            0 => format!("{:.0}", f64::from(value)),
            1 => format!("{:.1}", f64::from(value)),
            _ => format!("{:.2}", f64::from(value)),
        };
        buttons.push(format!(
            "{key}\u{1f}{min}\u{1f}{max}\u{1f}{step}\u{1f}{label}: {shown}"
        ));
    };
    for setting in ARM_SETTINGS {
        slider(buttons, setting, 3);
    }
    slider(buttons, CAMERA_DISTANCE, 2);
    slider(buttons, CAMERA_YAW, 0);
    slider(buttons, CAMERA_PITCH, 0);
    let (key, label) = ACTION_FRAMING;
    buttons.push(format!(
        "{label}: {}",
        if setting_flag(game, key, true) { "ON" } else { "OFF" }
    ));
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
            let speed = global_speed(game);
            game.native_set_setting(
                ID,
                "speed",
                &if speed >= 5.5 {
                    "0.5".into()
                } else {
                    format!("{:.1}", speed + 0.5)
                },
            );
        }
        2 => STATE.with(|s| *s.borrow_mut() = State::default()),
        3 => game.native_set_setting(
            ID,
            "hand_poses",
            if punchy_hands(game) { "horizon" } else { "punchy" },
        ),
        // Horizon PE: the camera numbers are sliders on the page, so these only ever run
        // for a page built before them; the arm numbers keep their old clicks.
        4..=8 => {
            let (key, _, default, step, min, max) = ARM_SETTINGS[button - 4];
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.3}"));
        }
        _ => {}
    }
}

// Authored skeletal delta calibrated against the same bone's rest transform.
// This preserves Horizon's item renderer and equipment coordinates; the full
// Punchy item mesh/physics/attachment renderer is a separate unfinished port.
fn bone_delta(s: &State, name: &str, alpha: f32) -> Mat4 {
    let Some(p) = &s.active else {
        return Mat4::IDENTITY;
    };
    let Some(base) = s.source.as_ref().and_then(|r| r.bones.get(name)) else {
        return Mat4::IDENTITY;
    };
    let time = if p.time < p.previous {
        p.time
    } else {
        p.previous + (p.time - p.previous) * alpha
    };
    let expression = p.previous_expression + (p.expression - p.previous_expression) * alpha;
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
fn hand_delta(s: &State, left: bool, alpha: f32) -> Mat4 {
    let Some(p) = &s.active else {
        return Mat4::IDENTITY;
    };
    let active_left = s.main_left != (p.hand == action::Hand::Off);
    if left != active_left
        && !punchy_engine::policy::dual_handed(&p.clip, p.time, s.offhand_item, s.offhand_item)
    {
        return Mat4::IDENTITY;
    }
    let side = if left { "left" } else { "right" };
    // Minecraft's authored model axes use X/Y opposite to first-person view.
    let flip = Mat4::from_scale(Vec3::new(-1., -1., 1.));
    flip * bone_delta(s, "camera", alpha)
        * bone_delta(s, "body", alpha)
        * bone_delta(s, &format!("{side}_arm"), alpha)
        * flip
}
pub(super) fn arms(game: &mut Game<'_>, alpha: f64, out: &mut Vec<Vertex>) {
    if !enabled(game)
        || game.spectator()
        || game.ui.hide_gui
        || game.sleeping.is_some()
        || !game.camera_type.first_person()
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
    let shown = game.hands_to_render();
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
            game.first_person_arm(left, m, packed, out);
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
            let dual = punchy_engine::policy::dual_handed(&p.clip, p.time, s.offhand_item, s.offhand_item);
            [!left || dual, left || dual]
        } else {
            [false, false]
        };
        let mut authored = [None, None];
        // Horizon PE: never authored. `hand_geometry` is the game's again (render.rs does not
        // cancel it), and an authored pose here transforms the game's own arm matrix: with a
        // hand-picked `arm_length`/`arm_scale` it drew the arm at the wrong scale, and the
        // held item without its arm at all. The pose layer stays compiled (PunchyStudio still
        // reaches it) but is not applied to what the game draws.
        if AUTHORED_POSES && s.enabled && game.native_setting(ID, "hand_poses").as_deref() == Some("punchy") {
            if let (Some(source), Some(tuning)) = (&s.source, &s.tuning) {
                if let Ok(skeleton) = punchy_engine::skeleton::Skeleton::new(&source.bones)
                {
                    let arm_settings: Vec<f32> = ARM_SETTINGS
                        .iter()
                        .map(|(key, _, default, ..)| arm_number(game, key, *default))
                        .collect();
                    for left in [false, true] {
                        let i = usize::from(left);
                        let h = usize::from(s.main_left != left);
                        let id = &s.last_items[h];
                        let owns = s.active.as_ref().is_some_and(|p| {
                            (s.main_left != (p.hand == action::Hand::Off)) == left
                                || punchy_engine::policy::dual_handed(&p.clip, p.time, s.offhand_item, s.offhand_item)
                        });
                        let animation = s.active.as_ref().map(|p| {
                            let t = if p.time < p.previous {
                                p.time
                            } else {
                                p.previous + (p.time - p.previous) * s.render_alpha
                            };
                            (&*p.clip, t, p.previous_expression+(p.expression-p.previous_expression)*s.render_alpha)
                        });
                        let weight = s.active.as_ref().map_or(1., |p| {
                            p.previous_weight + (p.weight - p.previous_weight) * s.render_alpha
                        });
                        // The same arm for every hand and item: length, size and place from the settings.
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
                        let factor = if owns && suppress_tuning { 1. - weight } else { 1. };
                        let frame=s.active.as_ref().map_or_else(
                            ||punchy_engine::attachments::sample_frame(&skeleton,left,None,1.,true),
                            |p|p.frame(&skeleton,left,s.main_left,s.offhand_item,s.render_alpha));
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
            }
        }
        s.render_count=s.render_count.saturating_add(1);
        if let Some(path)=std::env::var_os("PUNCHY_RENDER_DIAGNOSTICS") {
            let value=serde_json::json!({"frames":s.render_count,"authored_poses":authored.iter().flatten().count(),"active":active,
                "arm_matrices":authored.map(|p|p.map(|p|p.arm.to_cols_array())),"item_matrices":authored.map(|p|p.map(|p|p.item.to_cols_array()))});
            if let Ok(bytes)=serde_json::to_vec_pretty(&value){let _=std::fs::write(path,bytes);}
        }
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

// Called only after a successful client-side interaction, including offhand.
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
    use std::hash::{Hash, Hasher};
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
            // Source-hand and rendered-sync notifications are represented by the
            // playback hand and the forced stack at this renderer boundary.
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

// Capture the target before creative prediction removes the block. Source
// records start attempts too; relying only on Game.mining loses instant breaks.
pub(super) fn mining_attempt(game: &Game<'_>) {
    if game.native_window() && enabled(game) && !game.spectator() {
        STATE.with(|s| s.borrow_mut().mining_attempt = true);
    }
}

// ---------------------------------------------------------------------------
// Horizon PE: the third-person camera framing, kept from the later port. The
// hands are the game's own (`hand_poses` defaults to "horizon" below): only the
// camera moves, so nothing in the view can shake.
// ---------------------------------------------------------------------------

// Punchy! Moves' camera placement begins with a player-tunable third-person distance.
// The game's collision rays still clip this requested distance against the world.
pub(super) const CAMERA_DISTANCE: (&str, &str, f32, f32, f32, f32) =
    ("camera_distance", "Third-person camera distance", 1.0, 0.25, 0.5, 2.5);
pub(super) const CAMERA_YAW: (&str, &str, f32, f32, f32, f32) =
    ("camera_yaw", "Camera framing yaw", 0.0, 5.0, -45.0, 45.0);
pub(super) const CAMERA_PITCH: (&str, &str, f32, f32, f32, f32) =
    ("camera_pitch", "Camera framing pitch", 0.0, 5.0, -35.0, 35.0);
pub(super) const ACTION_FRAMING: (&str, &str) = ("action_framing", "Action-follow framing");

thread_local! {
    static CAMERA_FRAME: RefCell<(f32, Option<std::time::Instant>)> =
        const { RefCell::new((1.0, None)) };
    static CAMERA_ANGLES: RefCell<([f32; 2], Option<std::time::Instant>)> =
        const { RefCell::new(([0.0, 0.0], None)) };
}

/// Horizon PE: whether the player asked for Punchy's own hands (`hand_poses: punchy`).
/// Off unless asked: the game draws the hands, and only the camera framing is Punchy's.
fn punchy_hands(game: &Game<'_>) -> bool {
    game.native_setting(ID, "hand_poses").as_deref() == Some("punchy")
}

fn setting_flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key)
        .map(|value| value == "true")
        .unwrap_or(default)
}

fn action_framing(game: &Game<'_>) -> bool {
    let (key, _) = ACTION_FRAMING;
    setting_flag(game, key, true)
}

pub(super) fn camera_distance(game: &Game<'_>, _partial: f32, distance: &mut f32) {
    if !enabled(game) || game.camera_type.first_person() {
        return;
    }
    let (key, _, default, _, min, max) = CAMERA_DISTANCE;
    let multiplier = arm_number(game, key, default).clamp(min, max);
    let action_zoom = STATE.with(|state| {
        let state = state.borrow();
        let target = framing_target(game, &state);
        CAMERA_FRAME.with(|camera| {
            let now = std::time::Instant::now();
            let mut camera = camera.borrow_mut();
            let dt = camera
                .1
                .replace(now)
                .map_or(1.0 / 60.0, |last| now.duration_since(last).as_secs_f32())
                .clamp(0.0, 0.1);
            camera.0 = smooth_towards(camera.0, target, dt, 8.0);
            camera.0
        })
    });
    *distance = scaled_camera_distance(*distance, multiplier * action_zoom);
}

pub(super) fn camera_pose(game: &Game<'_>, yaw: &mut f32, pitch: &mut f32) {
    if !enabled(game) || game.camera_type.first_person() {
        return;
    }
    let (key, _, default, _, min, max) = CAMERA_YAW;
    let manual_yaw = arm_number(game, key, default).clamp(min, max);
    let auto_frame = action_framing(game);
    let strafe = if auto_frame {
        game.player
            .as_ref()
            .map_or(0.0, |player| player.applied_input[0])
    } else {
        0.0
    };
    let (action_yaw, action_active) = STATE.with(|state| {
        let state = state.borrow();
        (
            if auto_frame { active_action_yaw(&state) } else { 0.0 },
            auto_frame && is_framing_action(state.active.as_ref()),
        )
    });
    let mirror = if game.camera_type.is_mirrored() { -1.0 } else { 1.0 };
    let yaw_offset =
        framing_yaw_offset(manual_yaw, strafe * mirror, action_yaw * mirror);
    let (key, _, default, _, min, max) = CAMERA_PITCH;
    let manual_pitch = arm_number(game, key, default).clamp(min, max);
    let player = game.player.as_ref();
    let pitch_offset = framing_pitch_offset(
        manual_pitch,
        auto_frame && action_active,
        player.is_some_and(|p| p.fall_flying || p.flying),
        player.is_some_and(|p| p.swimming),
        player.is_some_and(|p| p.jumping || (!p.ground.on_ground && p.velocity.y > 0.05)),
        player.is_some_and(|p| !p.ground.on_ground && p.fall_distance > 0.2),
    )
    .clamp(min, max);
    let now = std::time::Instant::now();
    let (yaw_offset, pitch_offset) = CAMERA_ANGLES.with(|angles| {
        let mut angles = angles.borrow_mut();
        let dt = angles
            .1
            .replace(now)
            .map_or(1.0 / 60.0, |last| now.duration_since(last).as_secs_f32())
            .clamp(0.0, 0.1);
        angles.0[0] = smooth_towards(angles.0[0], yaw_offset, dt, 10.0);
        angles.0[1] = smooth_towards(angles.0[1], pitch_offset, dt, 10.0);
        (angles.0[0], angles.0[1])
    });
    (*yaw, *pitch) = offset_camera_angles(*yaw, *pitch, yaw_offset, pitch_offset);
}

fn offset_camera_angles(yaw: f32, pitch: f32, yaw_offset: f32, pitch_offset: f32) -> (f32, f32) {
    (yaw + yaw_offset, (pitch + pitch_offset).clamp(-89.0, 89.0))
}

fn framing_pitch_offset(
    manual: f32,
    action: bool,
    flying: bool,
    swimming: bool,
    rising: bool,
    falling: bool,
) -> f32 {
    let movement = if action {
        -2.0
    } else if flying {
        2.5
    } else if swimming {
        1.5
    } else if rising {
        0.75
    } else if falling {
        -1.5
    } else {
        0.0
    };
    manual + movement
}

fn framing_yaw_offset(manual: f32, strafe: f32, action: f32) -> f32 {
    let movement = if strafe.is_finite() {
        strafe.clamp(-1.0, 1.0) * 3.5
    } else {
        0.0
    };
    let active_hand = if action.is_finite() {
        action.clamp(-5.0, 5.0)
    } else {
        0.0
    };
    manual + movement + active_hand
}

fn active_action_yaw(state: &State) -> f32 {
    let Some(playback) = state
        .active
        .as_ref()
        .filter(|playback| is_framing_action(Some(playback)))
    else {
        return 0.0;
    };
    action_hand_yaw(playback.hand, state.main_left)
}

fn action_hand_yaw(hand: action::Hand, main_left: bool) -> f32 {
    let left = if hand == action::Hand::Main {
        main_left
    } else {
        !main_left
    };
    if left { 2.0 } else { -2.0 }
}

fn smooth_towards(current: f32, target: f32, dt: f32, rate: f32) -> f32 {
    if !current.is_finite() || !target.is_finite() || !dt.is_finite() || !rate.is_finite() {
        return current;
    }
    let blend = 1.0 - (-rate.max(0.0) * dt.clamp(0.0, 0.1)).exp();
    current + (target - current) * blend
}

fn framing_target(game: &Game<'_>, state: &State) -> f32 {
    if !action_framing(game) {
        return 1.0;
    }
    if is_framing_action(state.active.as_ref()) {
        return 0.84;
    }
    let Some(player) = game.player.as_ref() else {
        return 1.0;
    };
    if player.fall_flying || player.flying {
        1.12
    } else if player.swimming {
        0.92
    } else if player.sprinting {
        0.90
    } else if player.jumping || (!player.ground.on_ground && player.velocity.y > 0.05) {
        0.94
    } else if !player.ground.on_ground && player.fall_distance > 0.2 {
        1.04
    } else {
        1.0
    }
}

fn is_framing_action(playback: Option<&Playback>) -> bool {
    playback.is_some_and(|p| is_framing_action_name(&p.clip.name))
}

fn is_framing_action_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [
        "attack", "swing", "mining", "mine", "eat", "drink", "use", "throw", "bucket",
        "critical", "inspect", "equip",
    ]
    .iter()
    .any(|part| name.contains(part))
}

fn scaled_camera_distance(base: f32, multiplier: f32) -> f32 {
    if !base.is_finite() || !multiplier.is_finite() {
        return base;
    }
    (base * multiplier).clamp(0.0, 1024.0)
}
