// Horizon glue. This is an integration preview, not complete Punchy renderer parity.
use super::*;
use glam::{EulerRot, Mat4, Quat, Vec3};
use punchy_engine::player::Playback;
use punchy_engine::{Clip, Pose, actions as action, phases, resources};
use horizon_client::mobs::anim::BodyPose;
use mod_api::{SoundPlay, SoundSource};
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
    sound_cursor: punchy_engine::SoundCursor,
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
    body_installed: Option<Arc<dyn BodyPose>>,
    studio_cursor: usize,
    studio_pending: bool,
    studio_playback: bool,
    studio_paused: bool,
    studio_seek: f32,
    body_motion_mode: Option<&'static str>,
    body_motion_started_age: f32,
    body_motion_clip: Option<(Arc<Clip>, f32)>,
    body_transition: Option<(Arc<Clip>, f32)>,
    body_turn_transition: bool,
    body_last_yaw: Option<f32>,
    body_turn_accumulator: f32,
    body_idle_clip: Option<(String, Option<Arc<Clip>>)>,
}

#[derive(Clone, Copy, Debug)]
enum BodyMovement {
    Ground,
    Rising,
    Falling,
    SurfaceSwimming,
    UnderwaterSwimming,
    Floating,
    Climbing,
    Diving,
    MaceFalling,
    CreativeFlying,
    ElytraFlying,
}

#[derive(Clone, Copy, Debug)]
enum BodyAction {
    Attack,
    Mining,
    Use,
    Throw,
    Bucket,
    Bow,
}

#[derive(Debug)]
struct PunchyBodyPose {
    gait: f32,
    movement: BodyMovement,
    active: Option<(BodyAction, bool, f32)>,
    /// Clip-authored player-part transforms sampled from the active Punchy
    /// animation and layered over Horizon's third-person pose.
    authored_parts: Option<([Pose; 6], f32)>,
    movement_clip: Option<(Arc<Clip>, f32)>,
    movement_blend: f32,
}

impl BodyPose for PunchyBodyPose {
    fn pose(&self, age: f32, _at_rest: &[[f32; 9]; 6], poses: &mut [[f32; 9]; 6]) -> bool {
        if !age.is_finite() {
            return false;
        }
        let gait = if self.gait.is_finite() {
            self.gait.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let breath = (age * 0.08).sin() * 0.008;
        poses[1][3] += breath;
        let swing = (age * 0.55).sin() * gait * 0.14;
        poses[2][3] += swing;
        poses[3][3] -= swing;
        poses[4][3] -= swing * 1.25;
        poses[5][3] += swing * 1.25;
        match self.movement {
            BodyMovement::Ground => {}
            BodyMovement::Rising => {
                poses[1][3] -= 0.05;
                poses[2][3] -= 0.1;
                poses[3][3] -= 0.1;
                poses[4][3] -= 0.08;
                poses[5][3] -= 0.08;
            }
            BodyMovement::Falling => {
                poses[1][3] += 0.08;
                poses[2][3] += 0.1;
                poses[3][3] += 0.1;
                poses[4][3] += 0.1;
                poses[5][3] += 0.1;
            }
            BodyMovement::SurfaceSwimming => {
                let stroke = (age * 0.42).sin() * 0.22;
                poses[2][3] += stroke;
                poses[3][3] -= stroke;
                poses[4][3] += (age * 0.42 + 1.2).sin() * 0.16;
                poses[5][3] -= (age * 0.42 + 1.2).sin() * 0.16;
            }
            BodyMovement::UnderwaterSwimming => {
                let stroke = (age * 0.34).sin() * 0.3;
                poses[1][3] -= 0.12;
                poses[2][3] += stroke;
                poses[3][3] -= stroke;
                poses[4][3] += (age * 0.34 + 1.2).sin() * 0.22;
                poses[5][3] -= (age * 0.34 + 1.2).sin() * 0.22;
            }
            BodyMovement::Floating => {
                let drift = (age * 0.08).sin() * 0.025;
                poses[1][3] += 0.02;
                poses[2][3] += drift;
                poses[3][3] -= drift;
            }
            BodyMovement::Climbing => {
                let reach = (age * 0.5).sin() * 0.28;
                poses[2][3] += reach;
                poses[3][3] -= reach;
                poses[4][3] -= reach * 0.8;
                poses[5][3] += reach * 0.8;
            }
            BodyMovement::Diving => {
                poses[1][3] += 0.28;
                poses[2][3] -= 0.36;
                poses[3][3] -= 0.36;
                poses[2][5] += 0.16;
                poses[3][5] -= 0.16;
            }
            BodyMovement::MaceFalling => {
                poses[1][3] += 0.2;
                poses[2][3] -= 0.5;
                poses[3][3] -= 0.28;
                poses[2][5] += 0.1;
                poses[3][5] -= 0.06;
            }
            BodyMovement::CreativeFlying | BodyMovement::ElytraFlying => {
                poses[2][3] -= 0.18;
                poses[3][3] -= 0.18;
                poses[2][5] += 0.28;
                poses[3][5] -= 0.28;
            }
        }
        let movement_parts = self.movement_clip.as_ref().and_then(|(clip, start_age)| {
            let time = clip.local_time((age - *start_age).max(0.0) / 20.0);
            authored_body_parts(clip, time, time)
        });
        let mut changed = gait > 0.0 || !matches!(self.movement, BodyMovement::Ground);
        if let Some(parts) = movement_parts {
            let blend = if self.movement_blend.is_finite() {
                self.movement_blend.clamp(0.0, 1.0)
            } else {
                0.35
            };
            changed |= apply_authored_body_parts(poses, parts, blend);
        }
        let authored_parts = self.authored_parts;
        if let Some((parts, weight)) = authored_parts {
            changed |= apply_authored_body_parts(poses, parts, weight);
        }
        if authored_parts.is_none() {
            if let Some((action, left, weight)) = self.active {
                let weight = if weight.is_finite() {
                    weight.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (head, left_body) = poses.split_at_mut(3);
                match action {
                    BodyAction::Bow => {
                        head[2][3] -= 0.85 * weight;
                        left_body[0][3] -= 0.85 * weight;
                        head[2][4] += 0.12 * weight;
                        left_body[0][4] -= 0.12 * weight;
                    }
                    BodyAction::Attack => {
                        if left {
                            left_body[0][3] -= 0.75 * weight;
                        } else {
                            head[2][3] -= 0.75 * weight;
                        }
                    }
                    BodyAction::Mining => {
                        if left {
                            left_body[0][3] -= 0.28 * weight;
                        } else {
                            head[2][3] -= 0.28 * weight;
                        }
                    }
                    BodyAction::Use => {
                        if left {
                            left_body[0][3] -= 0.38 * weight;
                        } else {
                            head[2][3] -= 0.38 * weight;
                        }
                    }
                    BodyAction::Throw => {
                        if left {
                            left_body[0][3] -= 0.55 * weight;
                            left_body[0][4] -= 0.18 * weight;
                        } else {
                            head[2][3] -= 0.55 * weight;
                            head[2][4] += 0.18 * weight;
                        }
                    }
                    BodyAction::Bucket => {
                        if left {
                            left_body[0][3] -= 0.42 * weight;
                            left_body[0][5] += 0.1 * weight;
                        } else {
                            head[2][3] -= 0.42 * weight;
                            head[2][5] -= 0.1 * weight;
                        }
                    }
                }
                changed |= weight > 0.0;
            }
        }
        changed
    }
}

fn body_action(state: &State) -> Option<(BodyAction, bool, f32)> {
    let playback = state
        .active
        .as_ref()
        .filter(|playback| is_framing_action(Some(playback)))?;
    let name = playback.clip.name.to_ascii_lowercase();
    let kind = if name.contains("bow") || name.contains("crossbow") {
        BodyAction::Bow
    } else if name.contains("throw") {
        BodyAction::Throw
    } else if name.contains("bucket") {
        BodyAction::Bucket
    } else if name.contains("mining") || name.contains("mine") {
        BodyAction::Mining
    } else if name.contains("attack") || name.contains("swing") || name.contains("critical") {
        BodyAction::Attack
    } else {
        BodyAction::Use
    };
    let left = if playback.hand == action::Hand::Main {
        state.main_left
    } else {
        !state.main_left
    };
    Some((kind, left, playback.weight * playback.out_weight))
}

fn mace_ready(state: &State) -> bool {
    state.last_items.iter().any(|item| item == "minecraft:mace")
        || state.active.as_ref().is_some_and(|playback| playback.clip.name.contains("mace"))
}

fn classify_body_movement(game: &Game<'_>, state: &State) -> BodyMovement {
    let Some(player) = game.player.as_ref() else {
        return BodyMovement::Ground;
    };
    let speed = (player.velocity.x * player.velocity.x + player.velocity.z * player.velocity.z)
        .sqrt() as f32;
    if player.fall_flying {
        BodyMovement::ElytraFlying
    } else if player.flying {
        BodyMovement::CreativeFlying
    } else if player.on_climbable {
        BodyMovement::Climbing
    } else if player.swimming && player.is_under_water() {
        BodyMovement::UnderwaterSwimming
    } else if player.swimming {
        BodyMovement::SurfaceSwimming
    } else if player.fluids.was_touching_water && !player.ground.on_ground && speed < 0.04 {
        BodyMovement::Floating
    } else if !player.ground.on_ground && player.velocity.y > 0.05 {
        BodyMovement::Rising
    } else if !player.ground.on_ground
        && player.fall_distance > 2.5
        && player.velocity.y < -0.5
        && mace_ready(state)
    {
        BodyMovement::MaceFalling
    } else if !player.ground.on_ground
        && player.fluids.was_touching_water
        && player.fall_distance > 2.5
        && player.velocity.y < -0.5
    {
        BodyMovement::Diving
    } else if !player.ground.on_ground {
        BodyMovement::Falling
    } else {
        BodyMovement::Ground
    }
}

fn body_gait(game: &Game<'_>, state: &State) -> (f32, BodyMovement) {
    let Some(player) = game.player.as_ref() else {
        return (0.0, BodyMovement::Ground);
    };
    let speed = (player.velocity.x * player.velocity.x + player.velocity.z * player.velocity.z)
        .sqrt() as f32;
    let movement = classify_body_movement(game, state);
    if !speed.is_finite() {
        return (0.0, movement);
    }
    let mut gait = 0.08 + (speed / 0.22).clamp(0.0, 1.0) * 0.92;
    if !player.ground.on_ground {
        gait *= 0.25;
    }
    if player.swimming {
        gait *= 0.5;
    }
    if player.sprinting {
        gait = (gait * 1.2).min(1.0);
    }
    if player.flying || player.fall_flying {
        gait *= 0.2;
    }
    (gait, movement)
}

fn authored_body_parts(clip: &Clip, time: f32, expression: f32) -> Option<[Pose; 6]> {
    let mut parts = [Pose::default(); 6];
    let mut found = false;
    for (index, bone) in ["head", "body", "right_arm", "left_arm", "right_leg", "left_leg"]
        .into_iter()
        .enumerate()
    {
        let Some(track) = clip.tracks.get(bone) else {
            continue;
        };
        if track.position.is_empty() && track.rotation.is_empty() && track.scale.is_empty() {
            continue;
        }
        parts[index] = clip.sample(bone, time, expression);
        found = true;
    }
    found.then_some(parts)
}

fn apply_authored_body_parts(
    poses: &mut [[f32; 9]; 6],
    parts: [Pose; 6],
    weight: f32,
) -> bool {
    if !weight.is_finite() {
        return false;
    }
    let weight = weight.clamp(0.0, 1.0);
    if weight == 0.0 {
        return false;
    }
    let radians = std::f32::consts::PI / 180.0;
    for (index, part) in parts.into_iter().enumerate() {
        if part.position.is_finite() {
            poses[index][0] += part.position.x * weight;
            poses[index][1] += part.position.y * weight;
            poses[index][2] += part.position.z * weight;
        }
        if part.euler.is_finite() {
            poses[index][3] += part.euler.x * radians * weight;
            poses[index][4] += part.euler.y * radians * weight;
            poses[index][5] += part.euler.z * radians * weight;
        }
        if part.scale.is_finite() {
            let scale = part.scale.clamp(Vec3::splat(-8.0), Vec3::splat(8.0));
            poses[index][6] *= 1.0 + (scale.x - 1.0) * weight;
            poses[index][7] *= 1.0 + (scale.y - 1.0) * weight;
            poses[index][8] *= 1.0 + (scale.z - 1.0) * weight;
        }
    }
    true
}

fn body_motion_candidates(
    movement: BodyMovement,
    sprinting: bool,
    speed: f32,
    strafe: f32,
    forward: f32,
) -> &'static [&'static str] {
    match movement {
        BodyMovement::CreativeFlying => {
            &["punchy_moves_creative_flight", "creative_flight", "punchy_moves_flight", "flight"]
        }
        BodyMovement::ElytraFlying => {
            &["punchy_moves_elytra_flight", "elytra_flight", "punchy_moves_flight", "flight"]
        }
        BodyMovement::SurfaceSwimming if forward < -0.1 => {
            &["swiming_above-bk", "swiming_above", "new_walk_on_water_loop", "walk_on_water_loop"]
        }
        BodyMovement::SurfaceSwimming => {
            &["swiming_above", "new_walk_on_water_loop", "walk_on_water_loop", "swimming_surface"]
        }
        BodyMovement::UnderwaterSwimming if forward < -0.1 => {
            &["swiming-bk", "swiming", "rowing_back", "rowing", "crawl", "swim"]
        }
        BodyMovement::UnderwaterSwimming => {
            &["swiming", "rowing", "crawl", "swimming_underwater", "swim"]
        }
        BodyMovement::Floating => &["punchy_moves_float", "floating", "float"],
        BodyMovement::Climbing => &["punchy_moves_climb", "climb", "climb2"],
        BodyMovement::Diving => &["punchy_moves_dive", "dive", "fall_dive", "falling_in_water"],
        BodyMovement::MaceFalling => &["punchy_moves_mace_fall", "mace_fall"],
        BodyMovement::Rising if sprinting && speed > 0.12 => {
            &["punchy_moves_hoprun", "hoprun", "hop_run", "punchy_moves_jump", "jump"]
        }
        BodyMovement::Rising => &["punchy_moves_jump", "hoprun", "hop_run", "jump"],
        BodyMovement::Falling => &["punchy_moves_fall", "falling", "fall"],
        BodyMovement::Ground if speed > 0.04 && sprinting && strafe > 0.1 => {
            &[
                "punchy_moves_sprint_left",
                "punchy_moves_run_left",
                "sprint_left",
                "run_left",
                "punchy_moves_sprint",
                "punchy_moves_run",
                "sprint",
                "run",
            ]
        }
        BodyMovement::Ground if speed > 0.04 && sprinting && strafe < -0.1 => {
            &[
                "punchy_moves_sprint_right",
                "punchy_moves_run_right",
                "sprint_right",
                "run_right",
                "punchy_moves_sprint",
                "punchy_moves_run",
                "sprint",
                "run",
            ]
        }
        BodyMovement::Ground if speed > 0.04 && sprinting && forward < -0.1 => {
            &[
                "punchy_moves_sprint_backward",
                "punchy_moves_run_backward",
                "sprint_backward",
                "run_backward",
                "punchy_moves_sprint",
                "punchy_moves_run",
                "sprint",
                "run",
            ]
        }
        BodyMovement::Ground if speed > 0.04 && sprinting => {
            &["punchy_moves_sprint", "punchy_moves_run", "sprint", "run"]
        }
        BodyMovement::Ground if speed > 0.16 && strafe > 0.1 => {
            &[
                "punchy_moves_trot_left",
                "punchy_moves_trot",
                "trot_left",
                "trot",
                "punchy_moves_walk_left",
                "walk_left",
                "punchy_moves_walk",
                "walk",
            ]
        }
        BodyMovement::Ground if speed > 0.16 && strafe < -0.1 => {
            &[
                "punchy_moves_trot_right",
                "punchy_moves_trot",
                "trot_right",
                "trot",
                "punchy_moves_walk_right",
                "walk_right",
                "punchy_moves_walk",
                "walk",
            ]
        }
        BodyMovement::Ground if speed > 0.16 && forward < -0.1 => {
            &[
                "punchy_moves_trot_backward",
                "punchy_moves_trot",
                "trot_backward",
                "trot",
                "punchy_moves_walk_backward",
                "walk_backward",
                "punchy_moves_walk",
                "walk",
            ]
        }
        BodyMovement::Ground if speed > 0.16 => {
            &["punchy_moves_trot", "trot", "trot_cycle", "punchy_moves_walk", "walk", "walk_cycle"]
        }
        BodyMovement::Ground if speed > 0.04 && strafe > 0.1 => {
            &["punchy_moves_walk_left", "punchy_moves_strafe_left", "walk_left", "walk"]
        }
        BodyMovement::Ground if speed > 0.04 && strafe < -0.1 => {
            &["punchy_moves_walk_right", "punchy_moves_strafe_right", "walk_right", "walk"]
        }
        BodyMovement::Ground if speed > 0.04 && forward < -0.1 => {
            &["punchy_moves_walk_backward", "walk_backward", "walk"]
        }
        BodyMovement::Ground if speed > 0.04 => &["punchy_moves_walk", "walk", "walk_cycle"],
        BodyMovement::Ground => &["punchy_moves_idle", "idle", "idle_loop"],
    }
}

fn body_motion_mode(
    movement: BodyMovement,
    sprinting: bool,
    speed: f32,
    strafe: f32,
    forward: f32,
) -> &'static str {
    match movement {
        BodyMovement::CreativeFlying => "creative_flight",
        BodyMovement::ElytraFlying => "elytra_flight",
        BodyMovement::SurfaceSwimming if forward < -0.1 => "surface_swim_backward",
        BodyMovement::SurfaceSwimming => "surface_swim",
        BodyMovement::UnderwaterSwimming if forward < -0.1 => "underwater_swim_backward",
        BodyMovement::UnderwaterSwimming => "underwater_swim",
        BodyMovement::Floating => "float",
        BodyMovement::Climbing => "climb",
        BodyMovement::Diving => "dive",
        BodyMovement::MaceFalling => "mace_fall",
        BodyMovement::Rising if sprinting && speed > 0.12 => "hoprun",
        BodyMovement::Rising => "jump",
        BodyMovement::Falling => "fall",
        BodyMovement::Ground if speed <= 0.04 => "idle",
        BodyMovement::Ground if sprinting && strafe > 0.1 => "sprint_left",
        BodyMovement::Ground if sprinting && strafe < -0.1 => "sprint_right",
        BodyMovement::Ground if sprinting && forward < -0.1 => "sprint_backward",
        BodyMovement::Ground if sprinting => "sprint",
        BodyMovement::Ground if speed > 0.16 && strafe > 0.1 => "trot_left",
        BodyMovement::Ground if speed > 0.16 && strafe < -0.1 => "trot_right",
        BodyMovement::Ground if speed > 0.16 && forward < -0.1 => "trot_backward",
        BodyMovement::Ground if speed > 0.16 => "trot",
        BodyMovement::Ground if strafe > 0.1 => "walk_left",
        BodyMovement::Ground if strafe < -0.1 => "walk_right",
        BodyMovement::Ground if forward < -0.1 => "walk_backward",
        BodyMovement::Ground => "walk",
    }
}

fn body_transition_candidates(from: &str, to: &str) -> &'static [&'static str] {
    if to.starts_with("surface_swim")
        && !from.starts_with("surface_swim")
        && !from.starts_with("underwater_swim")
    {
        &[
            "new_walk_on_water_start",
            "walk_on_water_start_right",
            "walk_on_water_start_left",
        ]
    } else if from.starts_with("surface_swim")
        && !to.starts_with("surface_swim")
        && !to.starts_with("underwater_swim")
    {
        &[
            "new_walk_on_water_end",
            "walk_on_water_end_right",
            "walk_on_water_end_left",
        ]
    } else if to.starts_with("underwater_swim") && !from.starts_with("underwater_swim") {
        &["punchy_moves_swim_start", "swim_start", "swiming_start"]
    } else if from.starts_with("underwater_swim") && !to.starts_with("underwater_swim") {
        &["punchy_moves_swim_end", "swim_end", "swiming_end"]
    } else if to == "float" && from != "float" {
        &["punchy_moves_float_start", "float_start"]
    } else if from == "float" && to != "float" {
        &["punchy_moves_float_end", "float_end"]
    } else if to == "climb" && from != "climb" {
        &["punchy_moves_climb_start", "climb_start"]
    } else if from == "climb" && to != "climb" {
        &["punchy_moves_climb_stop", "climb_stop"]
    } else if to == "mace_fall" && from != "mace_fall" {
        &["punchy_moves_mace_fall_start", "mace_fall_start"]
    } else if from == "mace_fall" && to != "mace_fall" {
        &["punchy_moves_mace_fall_end", "mace_fall_end"]
    } else if to == "dive" && from != "dive" {
        &["punchy_moves_dive_start", "dive_start"]
    } else if from == "dive" && to != "dive" {
        &["punchy_moves_dive_end", "dive_end"]
    } else if to == "creative_flight" && from != "creative_flight" {
        &["punchy_moves_creative_flight_start", "creative_flight_start"]
    } else if from == "creative_flight" && to != "creative_flight" {
        &["punchy_moves_creative_flight_stop", "creative_flight_stop"]
    } else if to == "elytra_flight" && from != "elytra_flight" {
        &["punchy_moves_elytra_flight_start", "elytra_flight_start"]
    } else if from == "elytra_flight" && to != "elytra_flight" {
        &["punchy_moves_elytra_flight_stop", "elytra_flight_stop"]
    } else if matches!(from, "fall" | "jump" | "dive" | "mace_fall")
        && (to == "idle"
            || to.starts_with("walk")
            || to.starts_with("trot")
            || to.starts_with("sprint"))
    {
        &["punchy_moves_land", "landing", "land"]
    } else if to.starts_with("sprint") && !from.starts_with("sprint") {
        &["punchy_moves_sprint_start", "punchy_moves_run_start", "run_start", "sprint_start"]
    } else if from.starts_with("sprint") && !to.starts_with("sprint") {
        &["punchy_moves_sprint_stop", "punchy_moves_run_stop", "run_stop", "sprint_stop"]
    } else if to.starts_with("trot") && !from.starts_with("trot") {
        &["punchy_moves_trot_start", "trot_start"]
    } else if from.starts_with("trot") && !to.starts_with("trot") {
        &["punchy_moves_trot_stop", "trot_stop"]
    } else if to.starts_with("walk") && !from.starts_with("walk") {
        &["punchy_moves_walk_start", "walk_start"]
    } else if from.starts_with("walk") && !to.starts_with("walk") {
        &["punchy_moves_walk_stop", "walk_stop"]
    } else {
        &[]
    }
}

fn random_idle_clip(clips: &BTreeMap<String, Arc<Clip>>, seed: u64) -> Option<Arc<Clip>> {
    let candidates: Vec<_> = clips
        .iter()
        .filter(|(name, clip)| {
            (name.starts_with("punchy_moves_idle_random_") || name.starts_with("idle_random_"))
                && clip.looped
                && clip.length.is_finite()
                && clip.length > 0.0
        })
        .map(|(_, clip)| clip)
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let index = (seed as usize) % candidates.len();
    candidates.get(index).map(|clip| Arc::clone(*clip))
}

fn biome_idle_clip(
    clips: &BTreeMap<String, Arc<Clip>>,
    biome: &str,
) -> Option<Arc<Clip>> {
    let path = biome.rsplit(':').next().unwrap_or(biome);
    let namespaced = biome.replace(':', "_");
    let candidates = [
        format!("punchy_moves_idle_biome_{path}"),
        format!("punchy_moves_idle_biome_{namespaced}"),
        format!("idle_biome_{path}"),
        format!("idle_biome_{namespaced}"),
        format!("punchy_moves_idle_{path}"),
        format!("idle_{path}"),
        format!("biome_idle_{path}"),
    ];
    candidates.iter().find_map(|name| {
        clips.get(name).filter(|clip| clip.looped && clip.length.is_finite() && clip.length > 0.0).cloned()
    })
}

fn idle_clip_for_biome(
    clips: &BTreeMap<String, Arc<Clip>>,
    biome: &str,
    seed: u64,
) -> Option<Arc<Clip>> {
    let biome_clip = biome_idle_clip(clips, biome);
    let random_count = clips
        .iter()
        .filter(|(name, clip)| {
            (name.starts_with("punchy_moves_idle_random_") || name.starts_with("idle_random_"))
                && clip.looped
                && clip.length.is_finite()
                && clip.length > 0.0
        })
        .count();
    if let Some(clip) = biome_clip {
        if random_count == 0 || (seed as usize) % (random_count + 1) == 0 {
            return Some(clip);
        }
    }
    random_idle_clip(clips, seed)
}

fn camera_turn_candidates(delta: f32) -> &'static [&'static str] {
    if delta > 0.0 {
        &[
            "punchy_moves_camera_turn_right",
            "camera_turn_right",
            "punchy_moves_turn_right",
            "turn_right",
        ]
    } else {
        &[
            "punchy_moves_camera_turn_left",
            "camera_turn_left",
            "punchy_moves_turn_left",
            "turn_left",
        ]
    }
}

fn wrapped_yaw_delta(previous: f32, current: f32) -> f32 {
    (current - previous + 180.0).rem_euclid(360.0) - 180.0
}

fn body_movement_clip(game: &Game<'_>, state: &mut State) -> Option<(Arc<Clip>, f32)> {
    let player = game.player.as_ref()?;
    let speed =
        (player.velocity.x * player.velocity.x + player.velocity.z * player.velocity.z).sqrt() as f32;
    let speed = if speed.is_finite() { speed } else { 0.0 };
    let movement = classify_body_movement(game, state);
    let strafe = player.applied_input[0];
    let forward = player.applied_input[1];
    let mode = body_motion_mode(movement, player.sprinting, speed, strafe, forward);
    let age = game.player_model.as_ref().map_or(state.tick as f32, |model| model.age as f32);
    if state.body_motion_mode != Some(mode) {
        let previous = state.body_motion_mode.replace(mode);
        state.body_motion_started_age = age;
        state.body_idle_clip = None;
        state.body_turn_transition = false;
        state.body_transition = previous.and_then(|from| {
            body_transition_candidates(from, mode)
                .iter()
                .find_map(|name| state.clips.get(*name).cloned())
                .filter(|clip| clip.length.is_finite() && clip.length > 0.0)
                .map(|clip| (clip, age))
        });
    }
    let yaw_delta = state
        .body_last_yaw
        .replace(player.yaw)
        .map_or(0.0, |previous| wrapped_yaw_delta(previous, player.yaw));
    if mode == "idle"
        && state.active.is_none()
        && state.body_transition.is_none()
        && yaw_delta.is_finite()
    {
        state.body_turn_accumulator = (state.body_turn_accumulator + yaw_delta).clamp(-360.0, 360.0);
        if state.body_turn_accumulator.abs() >= 18.0 {
            let turn = state.body_turn_accumulator;
            state.body_turn_accumulator = 0.0;
            state.body_transition = camera_turn_candidates(turn)
                .iter()
                .find_map(|name| state.clips.get(*name).cloned())
                .filter(|clip| clip.length.is_finite() && clip.length > 0.0)
                .map(|clip| (clip, age));
            state.body_turn_transition = state.body_transition.is_some();
        }
    } else {
        state.body_turn_accumulator = 0.0;
    }
    if state.body_turn_transition && state.active.is_some() {
        state.body_transition = None;
        state.body_turn_transition = false;
    }
    if let Some((clip, start_age)) = state.body_transition.as_ref() {
        if (age - *start_age).max(0.0) / 20.0 < clip.length {
            return Some((clip.clone(), *start_age));
        }
        state.body_transition = None;
        state.body_turn_transition = false;
    }
    if mode == "idle" {
        let biome = game
            .biome_at([player.position.x, player.position.y, player.position.z])
            .to_owned();
        if state
            .body_idle_clip
            .as_ref()
            .is_none_or(|(cached_biome, _)| cached_biome != &biome)
        {
            state.body_idle_clip = Some((
                biome.clone(),
                idle_clip_for_biome(
                    &state.clips,
                    &biome,
                    state.body_motion_started_age.max(0.0) as u64,
                ),
            ));
        }
        if let Some((_, Some(clip))) = state.body_idle_clip.as_ref() {
            return Some((clip.clone(), state.body_motion_started_age));
        }
    } else {
        state.body_idle_clip = None;
    }
    body_motion_candidates(movement, player.sprinting, speed, strafe, forward)
        .iter()
        .find_map(|name| state.clips.get(*name).cloned())
        .map(|clip| (clip, state.body_motion_started_age))
}

fn body_clip_part_poses(playback: &Playback, alpha: f32) -> Option<([Pose; 6], f32)> {
    authored_body_parts(
        &playback.clip,
        playback.time_at(alpha),
        playback.expression_at(alpha),
    )
    .map(|parts| (parts, playback.weight * playback.out_weight))
}

fn clip_camera_angles(clip: &Clip, time: f32, expression: f32) -> Option<(f32, f32)> {
    let track = clip.tracks.get("camera")?;
    if track.rotation.is_empty() {
        return None;
    }
    let angles = clip.sample("camera", time, expression).euler;
    Some((angles.y, angles.x))
}

fn active_camera_angles(game: &Game<'_>, state: &State) -> (f32, f32) {
    let mut result = (0.0, 0.0);
    let mut action_camera_angles = false;
    if let Some(playback) = state.active.as_ref() {
        if let Some((yaw, pitch)) = clip_camera_angles(
            &playback.clip,
            playback.time_at(state.render_alpha),
            playback.expression_at(state.render_alpha),
        ) {
            let weight = (playback.weight * playback.out_weight).clamp(0.0, 1.0);
            result.0 += yaw * weight;
            result.1 += pitch * weight;
            action_camera_angles = true;
        }
    }
    if !action_camera_angles {
        if let Some((clip, start_age)) = state.body_motion_clip.as_ref() {
            let age = game
                .player_model
                .as_ref()
                .map_or(state.tick as f32, |model| model.age as f32);
            let time = clip.local_time((age - *start_age).max(0.0) / 20.0);
            if let Some((yaw, pitch)) = clip_camera_angles(clip, time, time) {
                result.0 += yaw;
                result.1 += pitch;
            }
        }
    }
    (result.0.clamp(-45.0, 45.0), result.1.clamp(-35.0, 35.0))
}

fn publish_body_pose(game: &mut Game<'_>, state: &mut State) {
    // Punchy! Moves' character animation is off on this port (`BODY_ANIMATION_ENABLED`): the
    // movement/idle clip layer and the authored body-part poses are what moved the player model
    // on its own, and they were not wanted beside the third-person camera controls. What stays is
    // this mod's other half — the third-person camera (distance, yaw, pitch, action framing) and
    // the first-person hands (`hand_geometry`, the arm and held-item controls).
    //
    // Clearing here also covers a state restored from an older settings file: any pose this mod
    // installed is taken back out before the early return.
    if !BODY_ANIMATION_ENABLED {
        clear_body_pose(game, state);
        state.body_motion_mode = None;
        state.body_motion_started_age = 0.0;
        state.body_motion_clip = None;
        return;
    }
    let (gait, movement) = body_gait(game, state);
    let active = body_action(state);
    let authored_parts = state
        .active
        .as_ref()
        .and_then(|playback| body_clip_part_poses(playback, state.render_alpha));
    let movement_clip = body_movement_clip(game, state);
    state.body_motion_clip = movement_clip.clone();
    let (_, _, default_blend, _, min_blend, max_blend) = MOTION_BLEND;
    let movement_blend = arm_number(game, MOTION_BLEND.0, default_blend).clamp(min_blend, max_blend);
    let Some(model) = game.player_model.as_mut() else {
        state.body_installed = None;
        return;
    };
    let current = model.emote.take();
    let ours = current
        .as_ref()
        .zip(state.body_installed.as_ref())
        .is_some_and(|(current, installed)| Arc::ptr_eq(current, installed));
    if !ours && current.is_some() {
        // Preserve other mods' poses and Horizon emotes rather than replacing them.
        model.emote = current;
        state.body_installed = None;
        return;
    }
    if gait <= 0.0 && active.is_none() && authored_parts.is_none() && movement_clip.is_none() {
        model.emote = None;
        state.body_installed = None;
        return;
    }
    let pose = Arc::new(PunchyBodyPose {
        gait,
        movement,
        active,
        authored_parts,
        movement_clip,
        movement_blend,
    }) as Arc<dyn BodyPose>;
    model.emote = Some(pose.clone());
    state.body_installed = Some(pose);
}

fn clear_body_pose(game: &mut Game<'_>, state: &mut State) {
    if let (Some(model), Some(installed)) = (game.player_model.as_mut(), state.body_installed.as_ref())
        && model
            .emote
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, installed))
    {
        model.emote = None;
    }
    state.body_installed = None;
}

fn reset_animation_state(state: &mut State) {
    let body_installed = state.body_installed.take();
    *state = State {
        body_installed,
        ..State::default()
    };
}

fn studio_start_clip(state: &mut State, name: &str, clip: Arc<Clip>) {
    state.playback_id = state.playback_id.wrapping_add(1);
    let from = state.active.take().map(Box::new);
    state.studio_playback = true;
    state.studio_paused = false;
    state.studio_seek = 0.0;
    state.active = Some(Playback {
        from,
        out_weight: 1.0,
        previous_out_weight: 1.0,
        id: state.playback_id,
        expression: 0.0,
        previous_expression: 0.0,
        return_fade: 0.25,
        skip_tick: false,
        clip,
        hand: action::Hand::Main,
        previous: 0.0,
        time: 0.0,
        multiplier: 1.0,
        looping: false,
        released: false,
        hold: false,
        fade: 0.18,
        stopping: false,
        weight: 0.0,
        previous_weight: 0.0,
    });
    state.status = format!("Studio preview: {name}");
}

fn studio_preview_next(state: &mut State) {
    let candidates: Vec<String> = state
        .clips
        .iter()
        .filter(|(name, clip)| {
            !name.starts_with("disable_punchy_moves_")
                && !name.ends_with("-bk")
                && clip.length.is_finite()
                && clip.length > 0.0
        })
        .map(|(name, _)| name.clone())
        .collect();
    if candidates.is_empty() {
        state.status = "Studio preview: no clips available".into();
        return;
    }
    let index = state.studio_cursor % candidates.len();
    state.studio_cursor = (index + 1) % candidates.len();
    let name = &candidates[index];
    if let Some(clip) = state.clips.get(name).cloned() {
        studio_start_clip(state, name, clip);
    }
}

fn studio_preview_motion(state: &mut State, label: &str, aliases: &[&str]) {
    let found = aliases.iter().find_map(|alias| {
        state.clips.get(*alias).and_then(|clip| {
            (clip.length.is_finite() && clip.length > 0.0).then(|| ((*alias).to_owned(), clip.clone()))
        })
    });
    if let Some((name, clip)) = found {
        studio_start_clip(state, &name, clip);
        state.status = format!("Studio preview · {label}: {name}");
    } else {
        state.status = format!("Studio preview · {label}: no matching clip");
    }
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
            "use_bucket" => &["bucket_use", "bucket_fill", "bucket_pour"],
            "throw_item" => &["throwing_in_right"],
            "throw_fishing_rod" => &["pull_fishing_rod", "throwing_in_right", "throw_item"],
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
        let mapped = self.state.tuning.as_ref().and_then(|t| {
            t.animation(&self.state.last_items[hand.index()], name, left)
                .or_else(|| {
                    matches!(name, "use_bucket" | "throw_item" | "throw_fishing_rod")
                        .then(|| t.animation(&self.state.last_items[hand.index()], "use_item", left))
                        .flatten()
                })
        });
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
fn merge_resource_pack_animations(
    clips: &mut BTreeMap<String, Clip>,
    bytes: &[u8],
) -> std::result::Result<(usize, usize), String> {
    let overlays = punchy_engine::load_clips(bytes)?;
    let mut replaced = 0;
    let mut added = 0;
    for (name, clip) in overlays {
        if clips.insert(name, clip).is_some() {
            replaced += 1;
        } else {
            added += 1;
        }
    }
    Ok((added + replaced, replaced))
}

fn merge_tuning_value(base: &mut serde_json::Value, overlay: serde_json::Value, key: Option<&str>) {
    use serde_json::Value;
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (field, value) in overlay {
                let target = if field == "defaultAnimations" && base.contains_key("default_animations") {
                    "default_animations"
                } else {
                    field.as_str()
                };
                merge_tuning_value(
                    base.entry(target.to_owned()).or_insert(Value::Null),
                    value,
                    Some(target),
                );
            }
        }
        (Value::Array(base), Value::Array(overlay))
            if matches!(key, Some("customGroups"))
                || matches!(key, Some("default_animations" | "defaultAnimations")) =>
        {
            let identity = if key == Some("customGroups") { "name" } else { "type" };
            for value in overlay {
                let name = value
                    .get(identity)
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                if let Some(existing) = name.as_deref().and_then(|name| {
                    base.iter_mut()
                        .find(|entry| entry.get(identity).and_then(Value::as_str) == Some(name))
                }) {
                    merge_tuning_value(existing, value, None);
                } else {
                    base.push(value);
                }
            }
        }
        (base, overlay) => *base = overlay,
    }
}

fn merge_resource_pack_tuning(
    tuning: &mut serde_json::Value,
    bytes: &[u8],
) -> std::result::Result<(), String> {
    let overlay: serde_json::Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if !overlay.is_object() {
        return Err("Punchy tuning overlay root must be an object".into());
    }
    merge_tuning_value(tuning, overlay, None);
    Ok(())
}

fn load(game: &Game<'_>, state: &mut State) {
    if state.attempted {
        return;
    }
    state.attempted = true;
    let result = resources::embedded().and_then(|r| {
        let mut clips = punchy_engine::load_clips(&r.animations)?;
        let animation_id = mod_api::Identifier::parse("punchy:animations/animations.json")
            .expect("static Punchy animation resource id is valid");
        let tuning_id = mod_api::Identifier::parse("minecraft:punchy/compat/tuning_template.json")
            .expect("static Punchy tuning resource id is valid");
        let mut pack_clips = 0;
        let mut pack_overrides = 0;
        let mut pack_tuning = false;
        let mut tuning = r.tuning.clone();
        let mut warning = None;
        if let Some(bytes) = game.resource(mod_api::PackType::ClientResources, &animation_id) {
            match merge_resource_pack_animations(&mut clips, &bytes) {
                Ok((loaded, replaced)) => {
                    pack_clips = loaded;
                    pack_overrides = replaced;
                }
                Err(error) => warning = Some(format!("Resource-pack animation file ignored: {error}")),
            }
        }
        if let Some(bytes) = game.resource(mod_api::PackType::ClientResources, &tuning_id) {
            let mut overlay = tuning.clone();
            match merge_resource_pack_tuning(&mut overlay, &bytes)
                .and_then(|()| punchy_engine::tuning::Tuning::parse(&overlay).map(|_| ()))
            {
                Ok(()) => {
                    tuning = overlay;
                    pack_tuning = true;
                }
                Err(error) => {
                    let message = format!("Resource-pack Punchy tuning ignored: {error}");
                    warning = Some(warning.map_or(message.clone(), |old| format!("{old}; {message}")));
                }
            }
        }
        Ok((r, clips, tuning, pack_clips, pack_overrides, pack_tuning, warning))
    });
    match result {
        Ok((source, clips, tuning, pack_clips, pack_overrides, pack_tuning, warning)) => {
            state.status = if pack_clips > 0 || pack_tuning {
                format!("{} clips loaded; {pack_clips} resource-pack clips ({pack_overrides} overrides); tuning override: {pack_tuning}", clips.len())
            } else {
                format!("{} clips loaded", clips.len())
            };
            state.clips = clips.into_iter().map(|(k, v)| (k, Arc::new(v))).collect();
            state.tuning = punchy_engine::tuning::Tuning::parse(&tuning).ok();
            state.source = Some(source);
            state.error = warning;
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
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            clear_body_pose(game, &mut state);
            state.body_last_yaw = None;
            state.body_turn_accumulator = 0.0;
        });
        return;
    }
    if !enabled(game) || game.player.is_none() {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            clear_body_pose(game, &mut s);
            s.active = None;
            s.machine = Default::default();
            s.consume = Default::default();
            s.mining = Default::default();
            s.forced_stack = None;
            s.successful_use = None;
            s.mining_attempt = false;
            s.studio_pending = false;
            s.studio_playback = false;
            s.studio_paused = false;
            s.studio_seek = 0.0;
            s.body_motion_mode = None;
            s.body_motion_started_age = 0.0;
            s.body_motion_clip = None;
            s.body_transition = None;
            s.body_turn_transition = false;
            s.body_last_yaw = None;
            s.body_turn_accumulator = 0.0;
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
    let sound_position = game
        .player
        .as_ref()
        .map(|player| [player.position.x, player.position.y, player.position.z]);
    STATE.with(|cell| {
        let mut s=cell.borrow_mut();load(game, &mut s);
        if s.source.is_none() {
            clear_body_pose(game, &mut s);
            return;
        }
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
                    s.studio_playback = false;
                    s.studio_paused = false;
                    s.studio_seek = 0.0;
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
        if std::mem::take(&mut s.studio_pending) {
            studio_preview_next(&mut s);
        }
        let seek = std::mem::take(&mut s.studio_seek);
        if s.studio_playback && seek.is_finite() && seek != 0.0 {
            if let Some(playback) = s.active.as_mut() {
                let length = playback.clip.length.max(0.0);
                let time = (playback.time + seek * length).clamp(0.0, length);
                playback.previous = time;
                playback.time = time;
                playback.previous_expression = time;
                playback.expression = time;
                playback.stopping = false;
                playback.out_weight = 1.0;
                s.sound_cursor.reset();
            }
        }
        let pause_preview = s.studio_playback && s.studio_paused;
        let mut sound_frame = None;
        let ended = if let Some(playback) = s.active.as_mut() {
            let previous_time = playback.time;
            let previous_expression = playback.expression;
            let previous_stopping = playback.stopping;
            let previous_out_weight = playback.out_weight;
            playback.advance(speed);
            if pause_preview {
                playback.time = previous_time;
                playback.expression = previous_expression;
                playback.stopping = previous_stopping;
                playback.out_weight = previous_out_weight;
            }
            sound_frame = Some((
                Arc::clone(&playback.clip),
                playback.id,
                playback.previous,
                playback.time,
            ));
            playback.stopping && playback.out_weight <= 0.0
        } else {
            false
        };
        let sounds = sound_frame.map_or_else(Vec::new, |(clip, id, entry, time)| {
            s.sound_cursor.sounds(&clip, id, id, entry, time)
        });
        if let Some(position) = sound_position {
            for sound in sounds.into_iter().filter(|sound| sound.contains(':')) {
                let sound = SoundPlay::at(&sound, SoundSource::Players, position);
                let _ = game.play_local_sound(&sound, 0);
            }
        }
        if ended {
            s.active = None;
            s.studio_playback = false;
            s.studio_paused = false;
            s.sound_cursor.reset();
        }
        publish_body_pose(game, &mut s);
        if let Some(path)=std::env::var_os("PUNCHY_DIAGNOSTICS") {
            let value=serde_json::json!({"loaded":s.source.is_some(),"resource_source":"embedded","clips":s.clips.len(),"error":s.error,
                "active":s.active.as_ref().map(|p|serde_json::json!({"name":p.clip.name,"time":p.time,"weight":p.weight,"speed":punchy_engine::playback::rate(&p.clip,p.time,speed,p.multiplier,1.)})),
                "swings":s.previous_swings,"mining":input.mining,"consume_phase":format!("{:?}",s.consume.phase()),"mining_phase":format!("{:?}",s.mining.phase())});
            if let Ok(bytes)=serde_json::to_vec_pretty(&value) {let _=std::fs::write(path,bytes);}
        }
    });
}

pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_playing() {
        return;
    }
    // F12 opens the mod's settings page even while Punchy is off, so its
    // switch is reachable from the keys alone.
    if key == game.native_mod_key(ID, "settings", "key.keyboard.f12") {
        game.open_native_mod_settings(ID);
        return;
    }
    if !enabled(game) {
        return;
    }
    if key == game.native_mod_key(ID, "inspect", "key.keyboard.f4") {
        STATE.with(|s| s.borrow_mut().inspect = true);
    }
    if key == game.native_mod_key(ID, "reload", "key.keyboard.f8") {
        STATE.with(|s| {
            let mut state = s.borrow_mut();
            reset_animation_state(&mut state);
        });
    }
}
/// Every hand is drawn as one holding a sword, tuned from Options > Mods > Punchy: key, label,
/// default, step a click adds, lowest and highest (past the highest it starts over at the lowest).
const ARM_SETTINGS: [(&str, &str, f32, f32, f32, f32); 5] = [
    ("arm_length", "Arm length", 1.5, 0.25, 1.0, 3.0),
    ("arm_scale", "Arm size", 0.809, 0.05, 0.5, 1.2),
    ("arm_x", "Arm X", 0.06, 0.02, -0.3, 0.3),
    ("arm_y", "Arm Y", -0.049, 0.05, -0.5, 0.5),
    ("arm_z", "Arm Z", -0.537, 0.1, -1.0, 0.5),
];

// The held model has its own scale, separate from the arm skeleton controls above.
// Keep the value bounded even if a settings file was edited by hand.
const ITEM_SCALE: (&str, &str, f32, f32, f32, f32) =
    ("item_scale", "Held item size", 1.0, 0.1, 0.5, 1.5);

// Punchy! Moves' character animation (the `punchy_moves_*` clip layer on the player model) is
// off: only this mod's third-person camera and its first-person hands are wanted here. The clip
// data and the playback engine stay compiled and reachable from PunchyStudio, so turning this back
// to `true` restores the body layer without touching anything else.
const BODY_ANIMATION_ENABLED: bool = false;

// Horizon PE: false keeps the hands exactly where the game draws them in first person. The
// procedural gait and arm motion this ports from Punchy (a bob, a roll and a lean keyed to the
// walk phase) read as a jitter in the hands on a phone, worst right after a jump: with the
// setting off, only the third-person camera framing (`camera_distance`, `camera_pose`) moves.
// Turning it back on restores the whole first-person layer, as the engine had it.
const FIRST_PERSON_HAND_MOTION: bool = false;

// Punchy! Moves' camera placement begins with a player-tunable third-person distance.
// The game's collision rays still clip this requested distance against the world.
const CAMERA_DISTANCE: (&str, &str, f32, f32, f32, f32) =
    ("camera_distance", "Third-person camera distance", 1.0, 0.25, 0.5, 2.5);
const CAMERA_YAW: (&str, &str, f32, f32, f32, f32) =
    ("camera_yaw", "Camera framing yaw", 0.0, 5.0, -45.0, 45.0);
const CAMERA_PITCH: (&str, &str, f32, f32, f32, f32) =
    ("camera_pitch", "Camera framing pitch", 0.0, 5.0, -35.0, 35.0);
const ACTION_FRAMING: (&str, &str) = ("action_framing", "Action-follow framing");
const MOTION_BLEND: (&str, &str, f32, f32, f32, f32) =
    ("movement_blend", "Body motion clip influence", 0.35, 0.05, 0.0, 1.0);
const MOTION_EDITOR_BUTTON_START: usize = 21;
const MOTION_PREVIEWS: [(&str, &[&str]); 13] = [
    ("Idle", &["punchy_moves_idle", "idle", "idle_loop"]),
    ("Walk", &["punchy_moves_walk", "walk", "walk_loop"]),
    ("Trot", &["punchy_moves_trot", "trot"]),
    ("Run / sprint", &["punchy_moves_sprint", "sprint", "run"]),
    ("Jump / hoprun", &["punchy_moves_jump", "jump", "hoprun"]),
    ("Fall", &["punchy_moves_fall", "falling", "fall"]),
    ("Surface swim", &["swiming_above", "new_walk_on_water_loop", "walk_on_water_loop"]),
    ("Underwater swim", &["swiming", "rowing", "crawl", "swim"]),
    ("Flight", &["punchy_moves_creative_flight", "creative_flight", "punchy_moves_flight", "flight"]),
    ("Float", &["punchy_moves_float", "floating", "float"]),
    ("Climb", &["punchy_moves_climb", "climb", "climb2"]),
    ("Dive", &["punchy_moves_dive", "dive", "fall_dive", "falling_in_water"]),
    ("Mace fall", &["punchy_moves_mace_fall", "mace_fall"]),
];
const MOTION_BLEND_BUTTON: usize = MOTION_EDITOR_BUTTON_START + MOTION_PREVIEWS.len();

thread_local! {
    static CAMERA_FRAME: RefCell<(f32, Option<std::time::Instant>)> =
        const { RefCell::new((1.0, None)) };
    static CAMERA_ANGLES: RefCell<([f32; 2], Option<std::time::Instant>)> =
        const { RefCell::new(([0.0, 0.0], None)) };
    static LOCOMOTION_PHASE: RefCell<(f32, Option<std::time::Instant>)> =
        const { RefCell::new((0.0, None)) };
}

pub(super) fn held_item_scale(game: &Game<'_>) -> f32 {
    let (key, _, default, _, min, max) = ITEM_SCALE;
    arm_number(game, key, default).clamp(min, max)
}

fn arm_number(game: &Game<'_>, key: &str, default: f32) -> f32 {
    game.native_setting(ID, key)
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

pub(super) fn camera_distance(game: &Game<'_>, _partial: f32, distance: &mut f32) {
    if !enabled(game) || game.camera_type.is_first_person() {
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
    if !enabled(game) || game.camera_type.is_first_person() {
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
    let (action_yaw, action_active, clip_angles) = STATE.with(|state| {
        let state = state.borrow();
        (
            if auto_frame { active_action_yaw(&state) } else { 0.0 },
            auto_frame && is_framing_action(state.active.as_ref()),
            active_camera_angles(game, &state),
        )
    });
    let mirror = if game.camera_type.is_mirrored() { -1.0 } else { 1.0 };
    let yaw_offset =
        framing_yaw_offset(manual_yaw, strafe * mirror, action_yaw * mirror) + clip_angles.0 * mirror;
    let (key, _, default, _, min, max) = CAMERA_PITCH;
    let manual_pitch = arm_number(game, key, default).clamp(min, max);
    let player = game.player.as_ref();
    let pitch_offset = (framing_pitch_offset(
        manual_pitch,
        auto_frame && action_active,
        player.is_some_and(|p| p.fall_flying || p.flying),
        player.is_some_and(|p| p.swimming),
        player.is_some_and(|p| p.jumping || (!p.ground.on_ground && p.velocity.y > 0.05)),
        player.is_some_and(|p| !p.ground.on_ground && p.fall_distance > 0.2),
    ) + clip_angles.1)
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
    if left { -4.0 } else { 4.0 }
}

fn first_person_locomotion(game: &Game<'_>, action_active: bool) -> (Mat4, [Mat4; 2]) {
    if !game.camera_type.first_person() {
        return (Mat4::IDENTITY, [Mat4::IDENTITY; 2]);
    }
    let Some(player) = game.player.as_ref() else {
        return (Mat4::IDENTITY, [Mat4::IDENTITY; 2]);
    };
    // Horizon PE: the hands stay where vanilla puts them in first person. The gait this
    // function used to weave into them (`first_person_gait`: a roll and a bob that the
    // client's own view bobbing already does) shook them whenever the player jumped, so
    // nothing here moves a hand now. Only the third-person framing below is kept.
    if !FIRST_PERSON_HAND_MOTION {
        return (Mat4::IDENTITY, [Mat4::IDENTITY; 2]);
    }
    let horizontal_speed = (player.velocity.x * player.velocity.x
        + player.velocity.z * player.velocity.z)
        .sqrt() as f32;
    if !horizontal_speed.is_finite() {
        return (Mat4::IDENTITY, [Mat4::IDENTITY; 2]);
    }
    let phase = LOCOMOTION_PHASE.with(|phase| {
        let now = std::time::Instant::now();
        let mut phase = phase.borrow_mut();
        let dt = phase
            .1
            .replace(now)
            .map_or(1.0 / 60.0, |last| now.duration_since(last).as_secs_f32())
            .clamp(0.0, 0.1);
        let rate = (1.5 + horizontal_speed * 120.0).clamp(1.5, 18.0);
        phase.0 = (phase.0 + rate * dt).rem_euclid(std::f32::consts::TAU);
        phase.0
    });
    let mut intensity = 0.08 + (horizontal_speed / 0.22).clamp(0.0, 1.0) * 0.92;
    if !player.ground.on_ground {
        intensity *= 0.25;
    }
    if player.swimming {
        intensity *= 0.35;
    }
    if player.flying || player.fall_flying {
        intensity *= 0.2;
    }
    if action_active {
        intensity *= 0.4;
    }
    let movement_deltas = first_person_arm_motion(
        player.swimming,
        player.flying || player.fall_flying,
        !player.ground.on_ground,
        phase,
        action_active,
    );
    (first_person_gait(phase, intensity), movement_deltas)
}

fn first_person_arm_motion(
    swimming: bool,
    flying: bool,
    airborne: bool,
    phase: f32,
    action_active: bool,
) -> [Mat4; 2] {
    if !phase.is_finite() {
        return [Mat4::IDENTITY; 2];
    }
    let weight = if action_active { 0.3 } else { 1.0 };
    if flying {
        [
            Mat4::from_rotation_z(0.18 * weight) * Mat4::from_rotation_x(-0.1 * weight),
            Mat4::from_rotation_z(-0.18 * weight) * Mat4::from_rotation_x(-0.1 * weight),
        ]
    } else if swimming {
        let stroke = (phase * 0.7).sin() * 0.16 * weight;
        [Mat4::from_rotation_x(stroke), Mat4::from_rotation_x(-stroke)]
    } else if airborne {
        [Mat4::from_rotation_x(-0.08 * weight); 2]
    } else {
        [Mat4::IDENTITY; 2]
    }
}

fn first_person_gait(phase: f32, intensity: f32) -> Mat4 {
    if !phase.is_finite() || !intensity.is_finite() {
        return Mat4::IDENTITY;
    }
    let intensity = intensity.clamp(0.0, 1.0);
    let side = phase.cos() * 0.003 * intensity;
    let bob = (phase * 2.0).sin() * 0.008 * intensity;
    let roll = phase.sin() * 0.012 * intensity;
    Mat4::from_translation(Vec3::new(side, bob, 0.0)) * Mat4::from_rotation_z(roll)
}

fn smooth_towards(current: f32, target: f32, dt: f32, rate: f32) -> f32 {
    if !current.is_finite() || !target.is_finite() || !dt.is_finite() || !rate.is_finite() {
        return current;
    }
    let blend = 1.0 - (-rate.max(0.0) * dt.clamp(0.0, 0.1)).exp();
    current + (target - current) * blend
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

fn framing_target(game: &Game<'_>, state: &State) -> f32 {
    if !action_framing(game) {
        return 1.0;
    }
    if is_framing_action(state.active.as_ref()) {
        return 0.84;
    }
    let Some(player) = game.player.as_ref() else { return 1.0 };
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

#[cfg(test)]
mod camera_tests {
    use super::{
        action, action_hand_yaw, authored_body_parts, body_motion_candidates,
        body_motion_mode, body_transition_candidates, clip_camera_angles, first_person_arm_motion,
        merge_resource_pack_animations, merge_resource_pack_tuning, biome_idle_clip,
        camera_turn_candidates, idle_clip_for_biome, random_idle_clip, wrapped_yaw_delta,
        first_person_gait,
        framing_pitch_offset, framing_yaw_offset,
        is_framing_action_name,
        offset_camera_angles, reset_animation_state, scaled_camera_distance, smooth_towards,
        studio_preview_next, BodyAction, BodyMovement, BodyPose, Clip, Pose, PunchyBodyPose, State,
    };
    use std::sync::Arc;

    #[test]
    fn camera_multiplier_is_bounded_and_preserves_vanilla_distance_at_one() {
        assert_eq!(scaled_camera_distance(4.0, 1.0), 4.0);
        assert_eq!(scaled_camera_distance(4.0, 1.5), 6.0);
        assert_eq!(scaled_camera_distance(800.0, 2.5), 1024.0);
        assert_eq!(scaled_camera_distance(4.0, 0.0), 0.0);
    }

    #[test]
    fn camera_multiplier_leaves_invalid_input_alone() {
        assert!(scaled_camera_distance(f32::NAN, 1.0).is_nan());
        assert_eq!(scaled_camera_distance(4.0, f32::INFINITY), 4.0);
    }

    #[test]
    fn framing_angles_apply_offsets_and_keep_pitch_inside_camera_limits() {
        assert_eq!(offset_camera_angles(90.0, 10.0, -15.0, 5.0), (75.0, 15.0));
        assert_eq!(offset_camera_angles(0.0, 87.0, 0.0, 10.0), (0.0, 89.0));
        assert_eq!(framing_yaw_offset(0.0, 1.0, 0.0), 3.5);
        assert_eq!(framing_yaw_offset(0.0, -1.0, 0.0), -3.5);
        assert_eq!(framing_yaw_offset(0.0, 9.0, 0.0), 3.5);
        assert_eq!(framing_yaw_offset(0.0, 0.0, 4.0), 4.0);
        assert_eq!(framing_yaw_offset(0.0, 0.0, 12.0), 5.0);
        assert_eq!(framing_pitch_offset(0.0, true, true, true, true, true), -2.0);
        assert_eq!(framing_pitch_offset(0.0, false, true, false, false, false), 2.5);
        assert_eq!(framing_pitch_offset(0.0, false, false, false, false, true), -1.5);
        assert_eq!(action_hand_yaw(action::Hand::Main, false), 4.0);
        assert_eq!(action_hand_yaw(action::Hand::Off, false), -4.0);
        assert_eq!(action_hand_yaw(action::Hand::Main, true), -4.0);
        assert_eq!(smooth_towards(1.0, 2.0, 0.0, 8.0), 1.0);
        assert_eq!(first_person_gait(0.0, 0.0), glam::Mat4::IDENTITY);
        assert_ne!(first_person_gait(1.0, 1.0), glam::Mat4::IDENTITY);
        assert_eq!(first_person_gait(f32::NAN, 1.0), glam::Mat4::IDENTITY);
        let swim_arms = first_person_arm_motion(
            true,
            false,
            false,
            std::f32::consts::FRAC_PI_2 / 0.7,
            false,
        );
        assert_ne!(swim_arms[0], swim_arms[1]);
        let flight_arms = first_person_arm_motion(false, true, false, 0.0, false);
        assert_ne!(flight_arms, [glam::Mat4::IDENTITY; 2]);
        let eased = smooth_towards(1.0, 0.84, 1.0 / 60.0, 8.0);
        assert!(eased < 1.0 && eased > 0.84);
    }

    #[test]
    fn action_framing_targets_only_action_clips() {
        for name in [
            "attack_1",
            "mining_sideways",
            "full_block_mining_loop",
            "eat_start",
            "drink_loop",
            "throw_item",
            "use_bucket",
            "use_bow_shoot_right",
            "use_shield",
        ] {
            assert!(is_framing_action_name(name), "{name}");
        }
        assert!(is_framing_action_name("new_inspect_right"));
        assert!(is_framing_action_name("equip_sword"));
        assert!(!is_framing_action_name("walk_idle"));
    }

    #[test]
    fn reset_keeps_ownership_of_the_installed_body_pose_until_cleanup() {
        let body: Arc<dyn BodyPose> = Arc::new(PunchyBodyPose {
            gait: 0.2,
            movement: BodyMovement::Ground,
            active: None,
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        });
        let mut state = State {
            body_installed: Some(body.clone()),
            ..State::default()
        };
        reset_animation_state(&mut state);
        assert!(state
            .body_installed
            .as_ref()
            .is_some_and(|installed| Arc::ptr_eq(installed, &body)));
    }

    #[test]
    fn studio_cycles_playable_clips_and_skips_disabled_or_backup_entries() {
        let make_clip = |name: &str| {
            Arc::new(Clip {
                name: name.into(),
                length: 1.0,
                looped: false,
                hold_on_last_frame: false,
                length_defined: true,
                loop_defined: true,
                tracks: Default::default(),
                effects: Default::default(),
                timeline: Vec::new(),
                sounds: Vec::new(),
            })
        };
        let mut state = State::default();
        for name in ["walk_cycle", "disable_punchy_moves_idle", "attack_1-bk", "attack_1"] {
            state.clips.insert(name.into(), make_clip(name));
        }
        studio_preview_next(&mut state);
        assert_eq!(state.status, "Studio preview: attack_1");
        assert_eq!(state.active.as_ref().map(|playback| &*playback.clip.name), Some("attack_1"));
        studio_preview_next(&mut state);
        assert_eq!(state.status, "Studio preview: walk_cycle");
    }

    #[test]
    fn resource_pack_animations_add_and_override_embedded_clips() {
        let mut clips = punchy_engine::load_clips(
            br#"{"animations":{"attack":{"animation_length":1,"bones":{"right_arm":{"rotation":[0,0,0]}}}}}"#,
        )
        .unwrap();
        let replaced = merge_resource_pack_animations(
            &mut clips,
            br#"{"animations":{"attack":{"animation_length":2,"bones":{"right_arm":{"rotation":[0,90,0]}}},"pack_idle":{"animation_length":3,"bones":{"left_arm":{"rotation":[0,0,45]}}}}}"#,
        )
        .unwrap();
        assert_eq!(replaced, (2, 1));
        assert_eq!(clips.len(), 2);
        assert_eq!(clips["attack"].length, 2.0);
        assert!(clips.contains_key("pack_idle"));
    }

    #[test]
    fn resource_pack_tuning_merges_nested_objects_and_keyed_lists() {
        let mut tuning = serde_json::json!({
            "item": { "SWORD": { "attack": { "name": "base", "trigger_on_input": true } } },
            "itemSpecific": { "minecraft:stick": { "kind": "TOOL" } },
            "customGroups": [{ "name": "TOOLS", "items": ["minecraft:stick"] }],
            "default_animations": [{ "type": "idle", "name": "idle" }]
        });
        merge_resource_pack_tuning(
            &mut tuning,
            br#"{
                "item": { "SWORD": { "attack": { "name": "pack_attack" } } },
                "itemSpecific": {
                    "minecraft:stick": { "attack": "stick_attack" },
                    "example:wand": { "kind": "OTHER" }
                },
                "customGroups": [
                    { "name": "TOOLS", "items": ["minecraft:stick", "minecraft:brush"] },
                    { "name": "WANDS", "items": ["example:wand"] }
                ],
                "defaultAnimations": [{ "type": "run", "name": "run" }]
            }"#,
        )
        .unwrap();
        assert_eq!(tuning["item"]["SWORD"]["attack"]["name"], "pack_attack");
        assert_eq!(tuning["item"]["SWORD"]["attack"]["trigger_on_input"], true);
        assert_eq!(tuning["itemSpecific"]["minecraft:stick"]["kind"], "TOOL");
        assert_eq!(tuning["itemSpecific"]["example:wand"]["kind"], "OTHER");
        assert_eq!(tuning["customGroups"].as_array().unwrap().len(), 2);
        assert_eq!(tuning["customGroups"][0]["items"].as_array().unwrap().len(), 2);
        assert_eq!(tuning["default_animations"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn random_idle_clip_selection_is_stable_and_ignores_one_shots() {
        let make_clip = |name: &str, looped: bool| {
            Arc::new(Clip {
                name: name.into(),
                length: 1.0,
                looped,
                hold_on_last_frame: false,
                length_defined: true,
                loop_defined: true,
                tracks: Default::default(),
                effects: Default::default(),
                timeline: Vec::new(),
                sounds: Vec::new(),
            })
        };
        let clips = std::collections::BTreeMap::from([
            ("idle_random_one_shot".into(), make_clip("idle_random_one_shot", false)),
            ("punchy_moves_idle_random_1".into(), make_clip("punchy_moves_idle_random_1", true)),
            ("punchy_moves_idle_random_2".into(), make_clip("punchy_moves_idle_random_2", true)),
        ]);
        assert_eq!(random_idle_clip(&clips, 1).unwrap().name, "punchy_moves_idle_random_2");
        assert_eq!(random_idle_clip(&clips, 1).unwrap().name, "punchy_moves_idle_random_2");
        assert!(random_idle_clip(&clips, 2).is_some());
    }

    #[test]
    fn biome_idles_and_camera_turns_use_clip_aliases() {
        let clip = Arc::new(Clip {
            name: "idle_biome_plains".into(),
            length: 2.0,
            looped: true,
            hold_on_last_frame: false,
            length_defined: true,
            loop_defined: true,
            tracks: Default::default(),
            effects: Default::default(),
            timeline: Vec::new(),
            sounds: Vec::new(),
        });
        let random = Arc::new(Clip {
            name: "idle_random_1".into(),
            length: 1.0,
            looped: true,
            hold_on_last_frame: false,
            length_defined: true,
            loop_defined: true,
            tracks: Default::default(),
            effects: Default::default(),
            timeline: Vec::new(),
            sounds: Vec::new(),
        });
        let clips = std::collections::BTreeMap::from([
            ("idle_biome_plains".into(), clip),
            ("idle_random_1".into(), random),
        ]);
        assert_eq!(biome_idle_clip(&clips, "minecraft:plains").unwrap().name, "idle_biome_plains");
        assert_eq!(idle_clip_for_biome(&clips, "minecraft:plains", 0).unwrap().name, "idle_biome_plains");
        assert_eq!(idle_clip_for_biome(&clips, "minecraft:plains", 1).unwrap().name, "idle_random_1");
        assert_eq!(camera_turn_candidates(1.0)[0], "punchy_moves_camera_turn_right");
        assert_eq!(camera_turn_candidates(-1.0)[0], "punchy_moves_camera_turn_left");
        assert!((wrapped_yaw_delta(179.0, -179.0) - 2.0).abs() < 1e-5);
        assert!((wrapped_yaw_delta(-179.0, 179.0) + 2.0).abs() < 1e-5);
    }

    #[test]
    fn body_animation_samples_authored_player_part_rotations() {
        let clips = punchy_engine::load_clips(
            br#"{"animations":{"action":{"animation_length":1,"effects":"use_keyframes_v2","bones":{"camera":{"rotation":{"0":[0,0,0],"1":[10,20,0]}},"head":{"position":{"0":[0,0,0],"1":[4,8,12]},"rotation":{"0":[0,0,0],"1":[0,0,90]},"scale":{"0":[1,1,1],"1":[2,0.5,1.5]}},"right_arm":{"rotation":{"0":[0,0,0],"1":[90,0,0]}},"left_arm":{"rotation":{"0":[0,0,0],"1":[0,90,0]}}}}}}"#,
        )
        .unwrap();
        let rotations = authored_body_parts(&clips["action"], 0.5, 0.5).unwrap();
        let camera = clip_camera_angles(&clips["action"], 0.5, 0.5).unwrap();
        assert!((camera.0 - 10.0).abs() < 1e-5);
        assert!((camera.1 - 5.0).abs() < 1e-5);
        assert!((rotations[0].euler.z - 45.0).abs() < 1e-5);
        assert!((rotations[2].euler.x - 45.0).abs() < 1e-5);
        assert!((rotations[3].euler.y - 45.0).abs() < 1e-5);
        assert_eq!(rotations[2].euler.y, 0.0);
        assert_eq!(rotations[3].euler.x, 0.0);
        assert_eq!(rotations[0].position, glam::Vec3::new(2.0, -4.0, 6.0));
        assert_eq!(rotations[0].scale, glam::Vec3::new(1.5, 0.75, 1.25));
    }

    #[test]
    fn body_motion_clips_follow_swimming_air_and_strafe_states() {
        assert_eq!(
            body_motion_candidates(BodyMovement::UnderwaterSwimming, false, 0.0, 0.0, 0.0)[0],
            "swiming"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::SurfaceSwimming, false, 0.0, 0.0, 0.0)[0],
            "swiming_above"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::UnderwaterSwimming, false, 0.2, 0.0, -1.0)[0],
            "swiming-bk"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Floating, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_float"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Climbing, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_climb"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Diving, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_dive"
        );
        let mace_fall = body_motion_candidates(BodyMovement::MaceFalling, false, 0.0, 0.0, 0.0);
        assert_eq!(mace_fall[0], "punchy_moves_mace_fall");
        assert!(!mace_fall.contains(&"attack_mace"));
        assert_eq!(
            body_motion_candidates(BodyMovement::Rising, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_jump"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Falling, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_fall"
        );
        let sprint_left = body_motion_candidates(BodyMovement::Ground, true, 0.3, 0.5, 1.0);
        assert_eq!(sprint_left[0], "punchy_moves_sprint_left");
        assert!(sprint_left.contains(&"punchy_moves_run_left"));
        assert!(sprint_left.contains(&"run"));
        assert_eq!(
            body_motion_candidates(BodyMovement::Ground, false, 0.3, -0.5, 1.0)[0],
            "punchy_moves_trot_right"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Ground, false, 0.1, -0.5, 1.0)[0],
            "punchy_moves_walk_right"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::CreativeFlying, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_creative_flight"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::ElytraFlying, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_elytra_flight"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Rising, true, 0.2, 0.0, 1.0)[0],
            "punchy_moves_hoprun"
        );
        assert_eq!(
            body_motion_candidates(BodyMovement::Ground, false, 0.0, 0.0, 0.0)[0],
            "punchy_moves_idle"
        );
        assert_eq!(
            body_motion_mode(BodyMovement::Ground, true, 0.3, 0.5, 1.0),
            "sprint_left"
        );
        assert_eq!(
            body_motion_mode(BodyMovement::Ground, false, 0.3, 0.0, 1.0),
            "trot"
        );
        assert_eq!(
            body_motion_mode(BodyMovement::MaceFalling, false, 0.0, 0.0, 0.0),
            "mace_fall"
        );
        assert_eq!(
            body_motion_mode(BodyMovement::Rising, true, 0.2, 0.0, 1.0),
            "hoprun"
        );
        assert_eq!(
            body_transition_candidates("idle", "surface_swim")[0],
            "new_walk_on_water_start"
        );
        assert_eq!(
            body_transition_candidates("surface_swim", "underwater_swim")[0],
            "new_walk_on_water_end"
        );
        assert_eq!(
            body_transition_candidates("fall", "idle")[0],
            "punchy_moves_land"
        );
        assert_eq!(
            body_transition_candidates("walk", "trot")[0],
            "punchy_moves_trot_start"
        );
        assert_eq!(
            body_transition_candidates("underwater_swim", "float")[0],
            "punchy_moves_float_start"
        );
        assert_eq!(
            body_transition_candidates("idle", "underwater_swim")[0],
            "punchy_moves_swim_start"
        );
        assert_eq!(
            body_transition_candidates("surface_swim", "underwater_swim_backward")[0],
            "punchy_moves_swim_start"
        );
        assert_eq!(
            body_transition_candidates("underwater_swim_backward", "surface_swim")[0],
            "punchy_moves_swim_end"
        );
        assert_eq!(
            body_transition_candidates("idle", "climb")[0],
            "punchy_moves_climb_start"
        );
        assert_eq!(
            body_transition_candidates("fall", "elytra_flight")[0],
            "punchy_moves_elytra_flight_start"
        );
        assert_eq!(
            body_transition_candidates("idle", "sprint")[0],
            "punchy_moves_sprint_start"
        );
        assert_eq!(
            body_transition_candidates("sprint", "idle")[0],
            "punchy_moves_sprint_stop"
        );
        assert_eq!(body_transition_candidates("sprint", "sprint_left"), &[]);
    }

    #[test]
    fn third_person_motion_clips_sample_at_player_model_age() {
        let clips = punchy_engine::load_clips(
            br#"{"animations":{"move":{"animation_length":1,"effects":"use_keyframes_v2","bones":{"right_arm":{"rotation":{"0":[0,0,0],"1":[90,0,0]}},"left_arm":{"rotation":{"0":[0,0,0],"1":[-90,0,0]}}}}}}"#,
        )
        .unwrap();
        let mut poses = [[0.0; 9]; 6];
        let pose = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::Ground,
            active: None,
            authored_parts: None,
            movement_clip: Some((Arc::new(clips["move"].clone()), 0.0)),
            movement_blend: 0.35,
        };
        assert!(pose.pose(10.0, &[[0.0; 9]; 6], &mut poses));
        let expected = 0.35 * std::f32::consts::FRAC_PI_4;
        assert!((poses[2][3] - expected).abs() < 1e-5);
        assert!((poses[3][3] + expected).abs() < 1e-5);

        let mut poses = [[0.0; 9]; 6];
        let tuned = PunchyBodyPose { movement_blend: 0.7, ..pose };
        assert!(tuned.pose(10.0, &[[0.0; 9]; 6], &mut poses));
        let tuned_expected = 0.7 * std::f32::consts::FRAC_PI_4;
        assert!((poses[2][3] - tuned_expected).abs() < 1e-5);
        assert!((poses[3][3] + tuned_expected).abs() < 1e-5);
    }

    #[test]
    fn third_person_gait_and_action_poses_are_additive_and_hand_aware() {
        let rest = [[0.0; 9]; 6];
        let mut poses = rest;
        let pose = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::Ground,
            active: Some((BodyAction::Attack, false, 1.0)),
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(pose.pose(0.0, &rest, &mut poses));
        assert_eq!(poses[2][3], -0.75);
        assert_eq!(poses[3][3], 0.0);

        let mut poses = rest;
        let pose = PunchyBodyPose {
            gait: 1.0,
            movement: BodyMovement::Ground,
            active: None,
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(pose.pose(std::f32::consts::FRAC_PI_2 / 0.55, &rest, &mut poses));
        assert!(poses[2][3] > 0.13);
        assert!(poses[3][3] < -0.13);
        assert!(poses[4][3] < poses[5][3]);

        let mut poses = rest;
        let bow = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::Ground,
            active: Some((BodyAction::Bow, false, 1.0)),
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(bow.pose(0.0, &rest, &mut poses));
        assert_eq!(poses[2][3], -0.85);
        assert_eq!(poses[3][3], -0.85);

        let mut poses = rest;
        let bucket = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::Ground,
            active: Some((BodyAction::Bucket, false, 1.0)),
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(bucket.pose(0.0, &rest, &mut poses));
        assert_eq!(poses[2][3], -0.42);
        assert_eq!(poses[2][5], -0.1);

        let mut poses = rest;
        let authored = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::Ground,
            active: Some((BodyAction::Attack, false, 1.0)),
            authored_parts: Some((
                [
                    Pose {
                        position: glam::Vec3::new(2.0, -4.0, 1.0),
                        euler: glam::Vec3::new(90.0, 60.0, -90.0),
                        scale: glam::Vec3::new(2.0, 0.5, 1.5),
                        ..Pose::default()
                    },
                    Pose::default(),
                    Pose { euler: glam::Vec3::new(45.0, -30.0, 60.0), ..Pose::default() },
                    Pose { euler: glam::Vec3::new(-90.0, 90.0, -45.0), ..Pose::default() },
                    Pose::default(),
                    Pose::default(),
                ],
                0.5,
            )),
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(authored.pose(0.0, &rest, &mut poses));
        assert!((poses[0][0] - 1.0).abs() < 1e-6);
        assert!((poses[0][1] + 2.0).abs() < 1e-6);
        assert!((poses[0][2] - 0.5).abs() < 1e-6);
        assert!((poses[0][3] - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
        assert!((poses[0][4] - std::f32::consts::FRAC_PI_6).abs() < 1e-6);
        assert!((poses[0][5] + std::f32::consts::FRAC_PI_4).abs() < 1e-6);
        assert!((poses[0][6] - 1.5).abs() < 1e-6);
        assert!((poses[0][7] - 0.75).abs() < 1e-6);
        assert!((poses[0][8] - 1.25).abs() < 1e-6);
        assert!((poses[2][3] - std::f32::consts::FRAC_PI_8).abs() < 1e-6);
        assert!((poses[2][4] + std::f32::consts::PI / 12.0).abs() < 1e-6);
        assert!((poses[3][5] + std::f32::consts::PI / 8.0).abs() < 1e-6);

        let mut poses = rest;
        let swim = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::SurfaceSwimming,
            active: None,
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(swim.pose(std::f32::consts::FRAC_PI_2 / 0.42, &rest, &mut poses));
        assert!(poses[2][3] > 0.21);
        assert!(poses[3][3] < -0.21);

        let mut poses = rest;
        let mace_fall = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::MaceFalling,
            active: None,
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(mace_fall.pose(0.0, &rest, &mut poses));
        assert_eq!(poses[2][3], -0.5);
        assert_eq!(poses[3][3], -0.28);

        let mut poses = rest;
        let flight = PunchyBodyPose {
            gait: 0.0,
            movement: BodyMovement::CreativeFlying,
            active: None,
            authored_parts: None,
            movement_clip: None,
            movement_blend: 0.35,
        };
        assert!(flight.pose(0.0, &rest, &mut poses));
        assert_eq!(poses[2][5], 0.28);
        assert_eq!(poses[3][5], -0.28);
    }
}

pub(super) fn settings(game: &Game<'_>, buttons: &mut Vec<String>) {
    let on = enabled(game);
    buttons.push(format!("Punchy preview: {}", if on { "ON" } else { "OFF" }));
    buttons.push(format!("Animation speed: {:.1}", global_speed(game)));
    buttons.push("Reload animations".into());
    buttons.push(format!(
        "Hand poses: {}",
        if game.native_setting(ID, "hand_poses").as_deref() == Some("horizon") {
            "Horizon"
        } else {
            "Punchy"
        }
    ));
    // Horizon PE: every number is a slider on the page, under the mod's own key
    // (`native_compat::old_button`): the label says min, max and step, then how it prints the
    // value. The drag writes the key, and `arm_number` reads it back here.
    let slider = |buttons: &mut Vec<String>,
                  (key, label, default, step, min, max): (&str, &str, f32, f32, f32, f32),
                  unit: &str,
                  decimals: usize| {
        let value = arm_number(game, key, default);
        // f32 -> its nearest f64, so 0.809 prints `0.809`, not `0.8090000152587891`.
        let shown = match decimals {
            0 => format!("{:.0}", f64::from(value)),
            1 => format!("{:.1}", f64::from(value)),
            2 => format!("{:.2}", f64::from(value)),
            _ => format!("{:.3}", f64::from(value)),
        };
        buttons.push(format!(
            "{key}\u{1f}{min}\u{1f}{max}\u{1f}{step}\u{1f}{label}: {shown}{unit}"
        ));
    };
    for setting in ARM_SETTINGS {
        slider(buttons, setting, "", 3);
    }
    slider(buttons, ITEM_SCALE, "×", 2);
    slider(buttons, CAMERA_DISTANCE, "×", 2);
    slider(buttons, CAMERA_YAW, "°", 0);
    slider(buttons, CAMERA_PITCH, "°", 0);
    let (key, label) = ACTION_FRAMING;
    buttons.push(format!("{label}: {}", if setting_flag(game, key, true) { "ON" } else { "OFF" }));
    buttons.push("PunchyStudio: preview next clip".into());
    let paused = STATE.with(|state| state.borrow().studio_paused);
    let pause_label = if paused {
        "PunchyStudio: resume"
    } else {
        "PunchyStudio: pause"
    };
    buttons.push(pause_label.into());
    buttons.push("PunchyStudio: step back 5%".into());
    buttons.push("PunchyStudio: step forward 5%".into());
    buttons.push("PunchyStudio: stop preview".into());
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        load(game, &mut s);
        buttons.push(s.error.clone().unwrap_or_else(|| s.status.clone()));
    });
    buttons.push("Movement clip audition · select a motion:".into());
    for (label, _) in MOTION_PREVIEWS {
        buttons.push(format!("Preview motion: {label}"));
    }
    let (key, label, default, ..) = MOTION_BLEND;
    buttons.push(format!("{label}: {:.2}", arm_number(game, key, default)));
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
        2 => STATE.with(|s| {
            let mut state = s.borrow_mut();
            reset_animation_state(&mut state);
        }),
        3 => game.native_set_setting(
            ID,
            "hand_poses",
            if game.native_setting(ID, "hand_poses").as_deref() == Some("horizon") {
                "punchy"
            } else {
                "horizon"
            },
        ),
        4..=8 => {
            let (key, _, default, step, min, max) = ARM_SETTINGS[button - 4];
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.3}"));
        }
        9 => {
            let (key, _, default, step, min, max) = ITEM_SCALE;
            let value = held_item_scale(game) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.2}"));
        }
        10 => {
            let (key, _, default, step, min, max) = CAMERA_DISTANCE;
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.2}"));
        }
        11 => {
            let (key, _, default, step, min, max) = CAMERA_YAW;
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.1}"));
        }
        12 => {
            let (key, _, default, step, min, max) = CAMERA_PITCH;
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.1}"));
        }
        13 => {
            let (key, _) = ACTION_FRAMING;
            game.native_set_setting(ID, key, if action_framing(game) { "false" } else { "true" });
        }
        14 if enabled(game) => STATE.with(|state| state.borrow_mut().studio_pending = true),
        15 => STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.studio_playback {
                state.studio_paused = !state.studio_paused;
            }
        }),
        16 => STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.studio_playback {
                state.studio_seek = (state.studio_seek - 0.05).clamp(-1.0, 1.0);
            }
        }),
        17 => STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.studio_playback {
                state.studio_seek = (state.studio_seek + 0.05).clamp(-1.0, 1.0);
            }
        }),
        18 => STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.studio_playback {
                state.studio_playback = false;
                state.studio_paused = false;
                state.studio_seek = 0.0;
                if let Some(playback) = state.active.as_mut() {
                    playback.looping = false;
                    playback.released = true;
                    playback.hold = false;
                    playback.stopping = true;
                    playback.return_fade = 0.18;
                }
            }
        }),
        MOTION_EDITOR_BUTTON_START..MOTION_BLEND_BUTTON if enabled(game) => {
            let (label, aliases) = MOTION_PREVIEWS[button - MOTION_EDITOR_BUTTON_START];
            STATE.with(|state| {
                let mut state = state.borrow_mut();
                load(game, &mut state);
                studio_preview_motion(&mut state, label, aliases);
            });
        }
        MOTION_BLEND_BUTTON => {
            let (key, _, default, step, min, max) = MOTION_BLEND;
            let value = arm_number(game, key, default) + step;
            let value = if value > max + 1e-4 { min } else { value };
            game.native_set_setting(ID, key, &format!("{value:.2}"));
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
// Horizon PE: this drew a second, whole set of first-person arms over the ones
// `punchy_geometry::render` already builds (its `arms` loop), with the gait and arm-motion layer
// that shook them when the player jumped. Nothing calls it now: the geometry's arms are the
// first-person hands. It is kept, turned off, so the layer can come back as it was.
pub(super) fn arms(game: &mut Game<'_>, alpha: f64, out: &mut Vec<Vertex>) {
    if !FIRST_PERSON_HAND_MOTION {
        return;
    }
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
        if s.enabled && game.native_setting(ID, "hand_poses").as_deref() != Some("horizon") {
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
        let (locomotion, movement_deltas) = if s.enabled {
            first_person_locomotion(game, s.active.is_some())
        } else {
            (Mat4::IDENTITY, [Mat4::IDENTITY; 2])
        };
        punchy_engine::horizon_pose::set_frame(punchy_engine::horizon_pose::Frame {
            authored,
            enabled: s.enabled,
            locomotion,
            movement_deltas,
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
        return punchy_engine::horizon_pose::authored_transform(left, pose.item);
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
        return punchy_engine::horizon_pose::authored_transform(left, pose.arm);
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

// Snapshot the game-dependent conditions at the injection site: a reference to Game
// here would overlap with the mutable prediction code surrounding remote-use hooks.
pub(super) fn used_state(
    native_window: bool,
    active: bool,
    used_hand: Hand,
    success: bool,
) {
    if success && native_window && active {
        STATE.with(|s| s.borrow_mut().successful_use = Some(hand(used_hand)));
    }
}

// Called after a successful client-side interaction, including offhand.
pub(super) fn used(game: &Game<'_>, used_hand: Hand, success: bool) {
    used_state(game.native_window(), enabled(game), used_hand, success);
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
