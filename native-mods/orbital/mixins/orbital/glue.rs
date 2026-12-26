// Native host glue for Orbital Laser v0.5.20: bridges `orbital_core::horizon_sdk::__host`
// to Starling's client, renderer (`render_slots`), `orbital_shapes`, `orbital_support`,
// and the windowed `orbital:work` / `orbital:answer` wire + server-side chunk-edit queue.

use crate::game::Game;
use crate::game::orbital_core::engine::__EXPORTS;
use crate::game::orbital_core::horizon_sdk::{
    __host::{self, Output},
    atlas as sdk_atlas, game as sdk_game, hud as sdk_hud, input as sdk_input, log as sdk_log,
    render as sdk_render, ui as sdk_ui, world as sdk_world,
};
use crate::game::orbital_support::{OrbitalBlockEdit, OrbitalBlockRun};
use horizon_client::{
    extras::Corner, extras_hud::Corners, hud::HudBatch, starling_mod_api::NativeMod, text::Text,
};
use horizon_client_render::render_slots::{ModPostRequest, WorldWarpRequest};
use mod_api::{Command, Heightmap, ScreenView, Shake, SoundPlay, SoundSource};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

pub(super) const MOD_ID: &str = "orbital";
const WORK_CHANNEL: &str = "orbital:work";
const WORK_FRAG_CHANNEL: &str = "orbital:wfrag";
const ANSWER_CHANNEL: &str = "orbital:answer";
const ANSWER_FRAG_CHANNEL: &str = "orbital:afrag";

const WIRE_CAP: usize = 1 << 20;
const FRAG_CHUNK: usize = 24_000;
const MAX_FRAGS: u16 = 48;
const WINDOW: usize = 16;
const RESEND_AFTER: Duration = Duration::from_secs(3);
const WAIT_MOST: Duration = Duration::from_secs(120);
const WAIT_NEIGHBOURS: Duration = Duration::from_secs(10);
const WAIT_PER_TICK: usize = 96;

const KIND_EDIT_WHOLE: u8 = 1;
const KIND_SURFACE: u8 = 2;
const KIND_READ_COLUMNS: u8 = 3;
const KIND_FLYING_SPEED: u8 = 4;
const KIND_EDIT_PACKED: u8 = 5;
const KIND_READ_COLUMN_STATES: u8 = 6;
const KIND_COMMANDS: u8 = 7;
const KIND_BATCH_HEADER: u8 = 9;
const KIND_ANSWER_SURFACE: u8 = 10;
const KIND_ANSWER_COLUMNS: u8 = 11;
const KIND_ANSWER_ACK: u8 = 12;

struct InFlightBatch {
    seq: u64,
    bytes: Vec<u8>,
    sent_at: Instant,
}

struct ClientRuntime {
    initialized: bool,
    failed: bool,
    tick_counter: u64,
    commands: Vec<String>,
    atlas_gen: Option<u64>,
    font_rev: Option<u64>,
    last_flying_sent: Option<Option<f32>>,
    close_requested: bool,
    epoch: u64,
    next_seq: u64,
    pending_items: Vec<Vec<u8>>,
    in_flight: VecDeque<InFlightBatch>,
    frag_next_id: u32,
    remote_budget: usize,
    answer_frags: HashMap<u32, FragAssembly>,
}

impl Default for ClientRuntime {
    fn default() -> Self {
        Self {
            initialized: false,
            failed: false,
            tick_counter: 0,
            commands: Vec::new(),
            atlas_gen: None,
            font_rev: None,
            last_flying_sent: None,
            close_requested: false,
            epoch: 1,
            next_seq: 1,
            pending_items: Vec::new(),
            in_flight: VecDeque::new(),
            frag_next_id: 1,
            remote_budget: 24,
            answer_frags: HashMap::new(),
        }
    }
}

struct FragAssembly {
    total: u16,
    parts: Vec<Option<Vec<u8>>>,
    started: Instant,
}

struct WaitingChunkEdit {
    dimension: String,
    cx: i32,
    cz: i32,
    started: Instant,
    edit: OrbitalBlockEdit,
}

#[derive(Default)]
struct ServerRuntime {
    waiting: VecDeque<WaitingChunkEdit>,
    forced_chunks: std::collections::HashSet<(String, i32, i32)>,
    last_seen: HashMap<u128, (u64, u64)>,
    work_frags: HashMap<(u128, u32), FragAssembly>,
    pending_to_player: VecDeque<(u128, &'static str, Vec<u8>)>,
    frag_next_id: u32,
}

thread_local! {
    static CLIENT: RefCell<ClientRuntime> = RefCell::new(ClientRuntime::default());
}

static LOCAL_ANSWERS: OnceLock<Mutex<Vec<Vec<u8>>>> = OnceLock::new();
static SERVER: OnceLock<Mutex<ServerRuntime>> = OnceLock::new();

fn local_answers() -> &'static Mutex<Vec<Vec<u8>>> {
    LOCAL_ANSWERS.get_or_init(|| Mutex::new(Vec::new()))
}

fn server_runtime() -> &'static Mutex<ServerRuntime> {
    SERVER.get_or_init(|| Mutex::new(ServerRuntime::default()))
}

pub fn list(mods: &mut Vec<NativeMod>) {
    mods.push(NativeMod {
        id: MOD_ID.to_owned(),
        title: "Orbital Laser 0.5.20".to_owned(),
        description: "Fifteen orbital strikes, the Uplink radial wheel, custom WGSL shaders, and 84 MB sound pack.".to_owned(),
        keys: vec![[
            "wheel".to_owned(),
            "Open the laser wheel".to_owned(),
            "key.keyboard.r".to_owned(),
        ]],
    });
}

pub fn register_content(mods: &mut crate::game::mods::ModsState, game_dir: &std::path::Path) {
    static CONTENT_HMOD: &[u8] = horizon_client::native_data!("orbital", "orbital-content.hmod");
    mods.orbital_register_content(game_dir, CONTENT_HMOD);
}

pub fn page(game: &mut Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id != MOD_ID {
        return;
    }
    buttons.push(format!("Sound pack: {}", game.orbital_sound_status()));
    if game.orbital_player_snapshot().is_some() {
        buttons.push("Open Uplink Wheel (/orbital wheel)".to_owned());
        buttons.push("Give Designator (/orbital give)".to_owned());
    }
}

pub fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != MOD_ID {
        return;
    }
    match button {
        0 => game.orbital_trigger_sound_pack(),
        1 => {
            game.native_mod_screen_close(MOD_ID);
            let mut ran = false;
            command(game, "orbital wheel", &mut ran);
        }
        2 => {
            let mut ran = false;
            command(game, "orbital give", &mut ran);
        }
        _ => {}
    }
}

fn sync_host_resources(game: &Game<'_>, rt: &mut ClientRuntime) {
    let (w, h, scale) = game.orbital_gui_metrics();
    let [mx, my] = game.native_cursor();
    let (render_dist, far_dist) = game.orbital_view_distances();
    let (font_rev, measurer) = if rt.font_rev == Some(game.orbital_gui_atlas().revision) {
        (rt.font_rev.unwrap_or(0), None)
    } else {
        let (rev, m) = game.orbital_text_measurer();
        rt.font_rev = Some(rev);
        (rev, Some(m))
    };
    let _ = font_rev;

    let (sprite_ver, blocks_cb, textures_cb) = game.orbital_sprite_callbacks();
    let update_atlas = rt.atlas_gen != Some(sprite_ver);
    if update_atlas {
        rt.atlas_gen = Some(sprite_ver);
    }

    __host::with(|s| {
        s.gui = sdk_ui::GuiMetrics {
            width: w,
            height: h,
            scale,
        };
        s.cursor = Some(sdk_ui::Point { x: mx, y: my });
        s.view = sdk_render::ViewDistances {
            render: render_dist,
            far: far_dist,
        };
        if let Some(m) = measurer {
            s.text_measure = Some(m);
        }
        if update_atlas || s.atlas.is_none() {
            let blocks_fn = blocks_cb.clone();
            let textures_fn = textures_cb.clone();
            s.atlas = Some(__host::Atlas {
                version: sprite_ver,
                blocks: Arc::new(move |names: &[String]| {
                    blocks_fn(names)
                        .into_iter()
                        .map(|opt| opt.map(convert_block_sprites))
                        .collect()
                }),
                textures: Arc::new(move |names: &[String]| {
                    textures_fn(names)
                        .into_iter()
                        .map(|opt| opt.map(convert_sprite_ref))
                        .collect()
                }),
            });
        }
        s.post_built = match horizon_client_render::render_slots::last_post_query() {
            Some((ver, _, _)) if horizon_client_render::render_slots::is_post_settled() => {
                Some(ver)
            }
            _ => None,
        };
        if let Some((src, ver)) = &s.warp_source {
            if horizon_client_render::render_slots::is_warp_ready(*ver) {
                s.warp_built = Some(*ver);
            } else {
                horizon_client_render::render_slots::prebuild_world_warp(src.clone(), *ver);
                s.warp_built = None;
            }
        } else {
            s.warp_built = None;
        }
    });
}

fn convert_sprite_ref(s: horizon_client::block_sprites::SpriteRef) -> sdk_atlas::Sprite {
    sdk_atlas::Sprite {
        array: s.array,
        layer: s.layer,
        animated: s.animated,
        cutout: s.cutout,
    }
}

fn convert_block_sprites(b: horizon_client::block_sprites::BlockSprites) -> sdk_atlas::BlockFaces {
    let sides = b
        .sides
        .into_iter()
        .map(|faces| {
            faces
                .into_iter()
                .map(|f| sdk_atlas::Face {
                    sprite: convert_sprite_ref(f.sprite),
                    rect: (f.rect[0], f.rect[1], f.rect[2], f.rect[3]),
                    inset: f.inset,
                    uv: (f.uv[0], f.uv[1], f.uv[2], f.uv[3], f.uv[4], f.uv[5]),
                    tint: match f.tint {
                        None => sdk_atlas::Tint::None,
                        Some(mod_api::client::mesher::TintSource::Grass) => sdk_atlas::Tint::Grass,
                        Some(mod_api::client::mesher::TintSource::Foliage) => {
                            sdk_atlas::Tint::Foliage
                        }
                        Some(mod_api::client::mesher::TintSource::DryFoliage) => {
                            sdk_atlas::Tint::DryFoliage
                        }
                        Some(mod_api::client::mesher::TintSource::Water) => sdk_atlas::Tint::Water,
                        Some(mod_api::client::mesher::TintSource::Fixed(c)) => {
                            sdk_atlas::Tint::Fixed(c)
                        }
                        Some(_) => sdk_atlas::Tint::None,
                    },
                    translucent: f.translucent,
                })
                .collect()
        })
        .collect();
    sdk_atlas::BlockFaces {
        sides,
        particle: b.particle.map(convert_sprite_ref),
        cube: b.cube,
    }
}

fn ensure_init(game: &mut Game<'_>, rt: &mut ClientRuntime) -> bool {
    if rt.initialized {
        return true;
    }
    if rt.failed {
        return false;
    }
    let data_dir = game.native_data_dir(MOD_ID);
    __host::with(|s| {
        *s = __host::State::default();
        s.name = "Orbital Laser".to_owned();
        s.id = MOD_ID.to_owned();
        s.data_dir = data_dir;
        s.logger = Some(Arc::new(|level, id, msg| match level {
            sdk_log::Level::Debug => log::debug!("[{id}] {msg}"),
            sdk_log::Level::Info => log::info!("[{id}] {msg}"),
            sdk_log::Level::Warn => log::warn!("[{id}] {msg}"),
            sdk_log::Level::Error => log::error!("[{id}] {msg}"),
        }));
    });
    sync_host_resources(game, rt);
    match (__EXPORTS.init)() {
        Ok(reg) => {
            rt.initialized = true;
            rt.commands = reg.commands;
            let claims = __host::with(|s| s.claims.clone());
            if !claims.is_empty() {
                game.native_claim_items(MOD_ID, &claims);
            }
            apply_host_outputs(game, rt);
            true
        }
        Err(err) => {
            log::error!("[orbital] init failed: {err}");
            rt.failed = true;
            false
        }
    }
}

fn shutdown_client(game: &mut Game<'_>, rt: &mut ClientRuntime) {
    if !rt.initialized {
        return;
    }
    game.native_mod_screen_close(MOD_ID);
    game.native_claim_items(MOD_ID, &[]);
    game.orbital_set_flying_speed(None);
    game.orbital_left_world();
    __host::with(|s| *s = __host::State::default());
    rt.initialized = false;
    rt.atlas_gen = None;
    rt.font_rev = None;
    rt.last_flying_sent = None;
    rt.close_requested = false;
    rt.pending_items.clear();
    rt.in_flight.clear();
    rt.answer_frags.clear();
}

fn fill_snapshot(game: &mut Game<'_>) {
    let player = game.orbital_player_snapshot();
    let clock = game.native_clock();
    let held = game.orbital_held();
    let view_hit = game.orbital_view_hit();
    let carried = game.orbital_carried();
    let uses = game.orbital_poll_use(MOD_ID);
    let mod_screen_now = game.native_mod_screen() == Some(MOD_ID);

    __host::with(|s| {
        if s.screen.is_some() && !mod_screen_now {
            s.screen = None;
            s.typed.clear();
            s.screen_keys.clear();
            s.scroll = 0.0;
            s.backdrop = (0.0, 0.0);
            s.events.push(sdk_input::Event::ScreenClosed);
        }
        s.snapshot = match player {
            Some(([x, y, z], [yaw, pitch], health, food, dimension, flying)) => __host::Snapshot {
                player: Some(sdk_game::Player {
                    x,
                    y,
                    z,
                    yaw,
                    pitch,
                    health,
                    food,
                    dimension,
                }),
                clock: clock.map(|c| sdk_game::Clock {
                    game_time: c.game_time.max(0) as u64,
                    day_time: c.day_time.max(0) as u64,
                }),
                held: held.map(
                    |(id, count, slot, custom_name, custom_data)| sdk_input::HeldItem {
                        id,
                        count,
                        slot,
                        custom_name,
                        custom_data,
                    },
                ),
                view_hit: view_hit.map(|(dist, [bx, by, bz], [hx, hy, hz], block)| {
                    (
                        dist,
                        sdk_world::Hit {
                            block_x: bx,
                            block_y: by,
                            block_z: bz,
                            x: hx,
                            y: hy,
                            z: hz,
                            block,
                        },
                    )
                }),
                carried,
                shiftable: true,
                flying,
            },
            None => __host::Snapshot::default(),
        };
        for (started, id, count, slot, custom_name, custom_data, ticks) in uses {
            let use_ev = sdk_input::ItemUse {
                item: sdk_input::HeldItem {
                    id,
                    count,
                    slot,
                    custom_name,
                    custom_data,
                },
                ticks,
            };
            s.events.push(if started {
                sdk_input::Event::UseStart(use_ev)
            } else {
                sdk_input::Event::UseStop(use_ev)
            });
        }
    });
}

fn apply_host_outputs(game: &mut Game<'_>, rt: &mut ClientRuntime) {
    if rt.close_requested {
        rt.close_requested = false;
        __host::with(|s| {
            s.screen = None;
            s.typed.clear();
            s.screen_keys.clear();
            s.scroll = 0.0;
            s.backdrop = (0.0, 0.0);
        });
        game.native_mod_screen_close(MOD_ID);
    }

    let (
        outputs,
        flying_speed,
        typing,
        blur_radius,
        post_req,
        post_query,
        warp_req,
        hold,
        hold_areas,
        hand_tint,
        view_offset,
    ) = __host::with(|s| {
        if let Some(l) = &s.linger
            && l.updated.elapsed().as_secs_f32() >= __host::LINGER_SECS
        {
            s.linger = None;
        }
        let typing = s.screen.as_ref().is_some_and(|shapes| {
            shapes
                .iter()
                .any(|sh| matches!(sh, sdk_ui::Shape::Label((t, _, _)) if t.ends_with('_')))
        });
        let blur = if s.screen.is_some() {
            s.backdrop.0
        } else if let Some(l) = &s.linger {
            l.blur
        } else {
            0.0
        };
        let blur_radius = (blur > 0.01).then(|| (blur * 10.0).clamp(1.0, 64.0));
        let post_req = s.post_source.as_ref().map(|(src, ver)| ModPostRequest {
            source: src.clone(),
            version: *ver,
            params: s.post_params.unwrap_or([0.0; __host::POST_PARAMS]),
            data: s.post_data.clone(),
            atlas: true,
            history: s.post_history,
        });
        let post_query = s.post_asked.map(|(ver, hist)| (ver, true, hist));
        let warp_req = match (&s.warp, &s.warp_source) {
            (Some(w), Some((src, ver))) => Some(WorldWarpRequest {
                source: src.clone(),
                version: *ver,
                params: s.post_params.unwrap_or([0.0; __host::POST_PARAMS]),
                data: s.warp_data.clone(),
                anchor: w.at,
                copies: w.copies,
                radius: w.radius,
            }),
            _ => None,
        };
        let hand_tint = s.hand_tint.filter(|t| {
            (t[0] - 1.0).abs() > 1e-4 || (t[1] - 1.0).abs() > 1e-4 || (t[2] - 1.0).abs() > 1e-4
        });
        let view_offset = (s.view_offset != [0.0; 3]).then_some(s.view_offset);
        (
            std::mem::take(&mut s.out),
            s.flying_speed,
            typing,
            blur_radius,
            post_req,
            post_query,
            warp_req,
            s.hold,
            s.hold_areas.clone(),
            hand_tint,
            view_offset,
        )
    });

    for out in outputs {
        match out {
            Output::Chat { name, text } => {
                game.orbital_chat_line(Text::literal(format!("[{name}] {text}")));
            }
            Output::Screen { open: true } => {
                let _ = game.native_mod_screen_open(MOD_ID);
            }
            Output::Screen { open: false } => {
                game.native_mod_screen_close(MOD_ID);
            }
            Output::Keys => {}
            Output::Sound {
                event,
                at,
                volume,
                pitch,
            } => {
                let id = if event.contains(':') {
                    event
                } else {
                    format!("minecraft:{event}")
                };
                let play = match at {
                    Some(pos) => SoundPlay::at(&id, SoundSource::Master, pos)
                        .with_volume(volume)
                        .with_pitch(pitch),
                    None => SoundPlay::ui(&id).with_volume(volume).with_pitch(pitch),
                };
                let _ = game.play_local_sound(&play, 0);
            }
            Output::Shake { strength, seconds } => {
                game.orbital_shake(strength, seconds);
            }
            Output::Push { velocity } => {
                game.orbital_push_player(velocity);
            }
            Output::Carry { delta, turn } => {
                let _ = game.orbital_carry_player(delta, turn);
            }
            Output::Shift { delta } => {
                game.orbital_shift_player(delta);
            }
            Output::Commands { commands } => {
                if let Some(item) = encode_commands(&commands) {
                    rt.pending_items.push(item);
                }
            }
            Output::Edit { edit } => {
                for item in encode_edit_items(&edit) {
                    rt.pending_items.push(item);
                }
            }
            Output::Surface {
                tag,
                columns,
                heightmap,
            } => {
                if let Some(item) = encode_surface_req(tag, &columns, heightmap) {
                    rt.pending_items.push(item);
                }
            }
            Output::Columns {
                tag,
                columns,
                heightmap,
                below,
                above,
                states,
            } => {
                if let Some(item) =
                    encode_columns_req(tag, &columns, heightmap, below, above, &states)
                {
                    rt.pending_items.push(item);
                }
            }
        }
    }

    if rt.last_flying_sent != Some(flying_speed) {
        rt.last_flying_sent = Some(flying_speed);
        game.orbital_set_flying_speed(flying_speed);
        rt.pending_items.push(encode_flying_speed(flying_speed));
    }

    game.native_mod_screen_typing(MOD_ID, typing);
    game.orbital_set_backdrop_blur(blur_radius);

    horizon_client_render::render_slots::set_mod_post_query(post_query);
    horizon_client_render::render_slots::set_mod_post(post_req);
    horizon_client_render::render_slots::set_world_warp(warp_req);
    horizon_client_render::render_slots::set_hold_world(hold, hold_areas);
    horizon_client_render::render_slots::set_hand_tint(hand_tint);
    horizon_client_render::render_slots::set_view_offset(view_offset);
}

pub fn register_client_commands(game: &mut Game<'_>, commands: &mut Vec<Command>) {
    if !game.native_window() || !game.native_on(MOD_ID) {
        return;
    }
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        if ensure_init(game, &mut rt) {
            for usage in &rt.commands {
                commands.push(Command::new(usage));
            }
        }
    });
}

pub fn command(game: &mut Game<'_>, line: &str, ran: &mut bool) {
    if *ran || !game.native_window() || !game.native_on(MOD_ID) {
        return;
    }
    let trimmed = line.trim().trim_start_matches('/');
    let Some(args) = (if trimmed == "orbital" {
        Some("")
    } else {
        trimmed.strip_prefix("orbital ").map(str::trim)
    }) else {
        return;
    };
    *ran = true;
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        if !ensure_init(game, &mut rt) {
            return;
        }
        fill_snapshot(game);
        sync_host_resources(game, &mut rt);
        match (__EXPORTS.command)("orbital", args) {
            Ok(Some(msg)) => {
                game.orbital_chat_line(Text::literal(format!("[Orbital Laser] {msg}")));
            }
            Ok(None) => {}
            Err(err) => {
                game.orbital_chat_line(Text::literal(format!("§c[Orbital Laser] {err}")));
            }
        }
        apply_host_outputs(game, &mut rt);
        flush_client_work(game, &mut rt);
    });
}

pub fn tick(game: &mut Game<'_>) {
    if !game.native_window() {
        return;
    }
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        if !game.native_on(MOD_ID) {
            shutdown_client(game, &mut rt);
            return;
        }
        game.orbital_poll_sound_pack();
        if !ensure_init(game, &mut rt) {
            return;
        }
        drain_local_answers(&mut rt);
        rt.remote_budget = 24;
        fill_snapshot(game);
        sync_host_resources(game, &mut rt);
        rt.tick_counter = rt.tick_counter.wrapping_add(1);
        let tick_no = rt.tick_counter;
        (__EXPORTS.tick)(tick_no);
        apply_host_outputs(game, &mut rt);
        flush_client_work(game, &mut rt);
        resend_stale_work(game, &mut rt);
    });
}

pub fn frame(game: &mut Game<'_>, elapsed: Duration) {
    if !game.native_window() {
        return;
    }
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        if !game.native_on(MOD_ID) {
            shutdown_client(game, &mut rt);
            return;
        }
        if game.orbital_follow_dimension() {
            __host::with(|s| {
                s.post_built = None;
                s.warp_built = None;
                s.view_offset = [0.0; 3];
                s.hold = false;
                s.hold_areas.clear();
            });
        }
        if !ensure_init(game, &mut rt) {
            return;
        }
        drain_local_answers(&mut rt);
        sync_host_resources(game, &mut rt);
        (__EXPORTS.frame)(elapsed.as_secs_f32().clamp(0.0, 1.0));
        apply_host_outputs(game, &mut rt);
        flush_client_work(game, &mut rt);
    });
}

pub fn level_load(game: &mut Game<'_>, _dimension: &str) {
    if !game.native_window() {
        return;
    }
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        rt.epoch = rt.epoch.wrapping_add(1).max(1);
        rt.next_seq = 1;
        rt.pending_items.clear();
        rt.in_flight.clear();
        rt.answer_frags.clear();
        rt.last_flying_sent = None;
    });
}

pub fn level_unload(game: &mut Game<'_>, _dimension: &str) {
    if !game.native_window() {
        return;
    }
    CLIENT.with(|cell| {
        let mut rt = cell.borrow_mut();
        if rt.initialized {
            let _ = (__EXPORTS.command)("orbital", "left-world");
            __host::with(|s| {
                s.snapshot = __host::Snapshot::default();
                s.out.clear();
                s.overlay.clear();
                s.linger = None;
                s.screen = None;
                s.panel = None;
                s.backdrop = (0.0, 0.0);
                s.hand_tint = None;
                s.view_offset = [0.0; 3];
                s.hold = false;
                s.hold_areas.clear();
                s.warp = None;
            });
        }
        rt.pending_items.clear();
        rt.in_flight.clear();
        rt.answer_frags.clear();
        rt.last_flying_sent = None;
        game.orbital_left_world();
    });
}

pub fn key(game: &mut Game<'_>, key_name: &str, pressed: bool) {
    if !game.native_window() || !game.native_on(MOD_ID) || !game.native_playing() {
        return;
    }
    let wheel = game.native_mod_key(MOD_ID, "wheel", "key.keyboard.r");
    if key_name == wheel {
        __host::with(|s| {
            s.events.push(if pressed {
                sdk_input::Event::KeyDown("wheel".to_owned())
            } else {
                sdk_input::Event::KeyUp("wheel".to_owned())
            });
        });
    }
}

pub fn hud_panel(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_window() || !game.native_on(MOD_ID) || game.orbital_hide_gui() {
        return;
    }
    let panel = __host::with(|s| s.panel.clone());
    let Some((corner, lines)) = panel else {
        return;
    };
    if lines.is_empty() {
        return;
    }
    let c = match corner {
        sdk_hud::Corner::TopLeft => Corner::TopLeft,
        sdk_hud::Corner::TopRight => Corner::TopRight,
        sdk_hud::Corner::BottomLeft => Corner::BottomLeft,
        sdk_hud::Corner::BottomRight => Corner::BottomRight,
    };
    let atlas = game.orbital_gui_atlas();
    let max_w = lines
        .iter()
        .map(|l| HudBatch::text_width(atlas, &l.text))
        .fold(0.0f32, f32::max);
    let box_w = max_w + 8.0;
    let box_h = lines.len() as f32 * 10.0 + 4.0;
    let (x, y) = corners.place(c, box_w, box_h);
    batch.fill(
        atlas,
        x,
        y,
        box_w,
        box_h,
        horizon_client_render::hud::rgba(0, 0, 0, 0x70),
    );
    for (i, line) in lines.iter().enumerate() {
        let [_, r, g, b] = line.color.to_be_bytes();
        batch.text(
            atlas,
            &line.text,
            x + 4.0,
            y + 3.0 + i as f32 * 10.0,
            horizon_client_render::hud::rgba(r, g, b, 255),
            true,
        );
    }
}

pub fn gui_layer_post(game: &Game<'_>, layer: &str, draw: &mut HudBatch) {
    if layer != "minecraft:sleep_overlay"
        || !game.native_window()
        || !game.native_on(MOD_ID)
        || game.orbital_hide_gui()
    {
        return;
    }
    let (mut shapes, holding_designator) = __host::with(|s| {
        let holding = s
            .snapshot
            .held
            .as_ref()
            .is_some_and(|h| h.id == "orbital:laser_designator");
        (s.overlay.clone(), holding)
    });
    if holding_designator && game.orbital_touch_ui() && game.native_playing() {
        let pill = sdk_ui::Rect {
            x: (draw.width - 64.0).max(6.0),
            y: (draw.height - 46.0).max(6.0),
            w: 56.0,
            h: 22.0,
        };
        shapes.push(sdk_ui::Shape::Rounded((
            pill,
            4.0,
            0xC80C_121A,
            Some(sdk_ui::Stroke {
                width: 1.0,
                color: 0xB064_DCFF,
                dash_on: 0.0,
                dash_off: 0.0,
            }),
        )));
        shapes.push(sdk_ui::Shape::Label((
            "UPLINK".to_owned(),
            sdk_ui::Point {
                x: pill.x + pill.w * 0.5,
                y: pill.y + 7.5,
            },
            sdk_ui::LabelStyle {
                size: 0.85,
                color: 0xFFE6_F4FF,
                align: sdk_ui::Align::Center,
                shadow: true,
            },
        )));
    }
    if !shapes.is_empty() {
        crate::game::orbital_shapes::draw_shapes(game, draw, &shapes);
    }
}

fn close_pill_rect(width: f32) -> sdk_ui::Rect {
    sdk_ui::Rect {
        x: (width - 58.0).max(6.0),
        y: 8.0,
        w: 50.0,
        h: 20.0,
    }
}

pub fn screen_render_post(game: &Game<'_>, draw: &mut HudBatch, _screen: &ScreenView<'_>) {
    if !game.native_window() || game.native_mod_screen() != Some(MOD_ID) {
        return;
    }
    let (dim, shapes) = __host::with(|s| (s.backdrop.1, s.screen.clone()));
    let Some(mut shapes) = shapes else {
        return;
    };
    if dim > 0.001 {
        let a = (dim.clamp(0.0, 1.0) * 180.0).round() as u32;
        shapes.insert(
            0,
            sdk_ui::Shape::Basic(sdk_ui::Draw::Fill((
                sdk_ui::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: draw.width,
                    h: draw.height,
                },
                a << 24,
            ))),
        );
    }
    if game.orbital_touch_ui() {
        let pill = close_pill_rect(draw.width);
        shapes.push(sdk_ui::Shape::Rounded((
            pill,
            4.0,
            0xC80C_121A,
            Some(sdk_ui::Stroke {
                width: 1.0,
                color: 0xB064_DCFF,
                dash_on: 0.0,
                dash_off: 0.0,
            }),
        )));
        shapes.push(sdk_ui::Shape::Label((
            "CLOSE".to_owned(),
            sdk_ui::Point {
                x: pill.x + pill.w * 0.5,
                y: pill.y + 6.5,
            },
            sdk_ui::LabelStyle {
                size: 0.85,
                color: 0xFFE6_F4FF,
                align: sdk_ui::Align::Center,
                shadow: true,
            },
        )));
    }
    crate::game::orbital_shapes::draw_shapes(game, draw, &shapes);
}

pub fn post_blur_draw(game: &Game<'_>, batch: &mut HudBatch) {
    if !game.native_window() || !game.native_on(MOD_ID) || game.native_mod_screen() == Some(MOD_ID)
    {
        return;
    }
    let linger = __host::with(|s| {
        if let Some(l) = &s.linger {
            if l.updated.elapsed().as_secs_f32() < __host::LINGER_SECS {
                return Some((l.dim, l.shapes.clone()));
            }
            s.linger = None;
        }
        None
    });
    let Some((dim, mut shapes)) = linger else {
        return;
    };
    if dim > 0.001 {
        let a = (dim.clamp(0.0, 1.0) * 180.0).round() as u32;
        shapes.insert(
            0,
            sdk_ui::Shape::Basic(sdk_ui::Draw::Fill((
                sdk_ui::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: batch.width,
                    h: batch.height,
                },
                a << 24,
            ))),
        );
    }
    crate::game::orbital_shapes::draw_shapes(game, batch, &shapes);
}

pub fn screen_mouse_down(
    game: &Game<'_>,
    screen: &ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    if !game.native_window() || game.native_mod_screen() != Some(MOD_ID) {
        return;
    }
    *canceled = true;
    let [mx, my] = screen.mouse;
    if button == 0 && game.orbital_touch_ui() {
        let pill = close_pill_rect(screen.rect[2]);
        if mx >= pill.x && mx <= pill.x + pill.w && my >= pill.y && my <= pill.y + pill.h {
            __host::with(|s| s.events.push(sdk_input::Event::ScreenClosed));
            CLIENT.with(|c| c.borrow_mut().close_requested = true);
            return;
        }
    }
    if (0..=2).contains(&button) {
        __host::with(|s| {
            s.events
                .push(sdk_input::Event::ScreenClick(sdk_input::Click {
                    x: mx,
                    y: my,
                    button: button as u32,
                }));
        });
    }
}

pub fn screen_scrolled(
    game: &Game<'_>,
    _screen: &ScreenView<'_>,
    scroll: [f64; 2],
    canceled: &mut bool,
) {
    if !game.native_window() || game.native_mod_screen() != Some(MOD_ID) {
        return;
    }
    *canceled = true;
    let dy = scroll[1] as f32;
    if dy.is_finite() && dy != 0.0 {
        __host::with(|s| s.scroll += dy);
    }
}

pub fn screen_key_down(
    game: &Game<'_>,
    _screen: &ScreenView<'_>,
    key_name: &str,
    repeat: bool,
    canceled: &mut bool,
) {
    if !game.native_window() || game.native_mod_screen() != Some(MOD_ID) {
        return;
    }
    if key_name == "key.keyboard.escape" {
        __host::with(|s| s.events.push(sdk_input::Event::ScreenClosed));
        return;
    }
    *canceled = true;
    let wheel = game.native_mod_key(MOD_ID, "wheel", "key.keyboard.r");
    __host::with(|s| {
        if !repeat && key_name == wheel {
            s.screen_keys.push("wheel".to_owned());
        }
        s.typed.push(sdk_input::Typed::Key(key_name.to_owned()));
    });
}

pub fn screen_char_typed(game: &Game<'_>, _screen: &ScreenView<'_>, c: char, canceled: &mut bool) {
    if !game.native_window() || game.native_mod_screen() != Some(MOD_ID) || c.is_control() {
        return;
    }
    *canceled = true;
    __host::with(|s| s.typed.push(sdk_input::Typed::Text(c.to_string())));
}

pub fn camera_shake(game: &Game<'_>, partial: f32, shake: &mut Shake) {
    if game.native_window() && game.native_on(MOD_ID) {
        game.orbital_apply_camera_shake(partial, shake);
    }
}

pub fn menu_background(game: &Game<'_>, radius: &mut Option<f32>) {
    if game.native_window() && game.native_on(MOD_ID) {
        game.orbital_apply_menu_blur(radius);
    }
}

// ---------------------------------------------------------------------------
// Wire protocol (`orbital:work` & `orbital:answer`) + Server `Waiting` queue
// ---------------------------------------------------------------------------

fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    put_u32(out, b.len() as u32);
    out.extend_from_slice(b);
}

struct WireReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> WireReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn is_empty(&self) -> bool {
        self.pos >= self.buf.len()
    }
    fn u8(&mut self) -> Option<u8> {
        let v = *self.buf.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    fn u16(&mut self) -> Option<u16> {
        let s = self.buf.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        let s = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn i32(&mut self) -> Option<i32> {
        let s = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn u64(&mut self) -> Option<u64> {
        let s = self.buf.get(self.pos..self.pos + 8)?;
        self.pos += 8;
        Some(u64::from_le_bytes([
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
        ]))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_bits(self.u32()?))
    }
    fn str(&mut self, max_len: usize) -> Option<String> {
        let len = self.u32()? as usize;
        if len > max_len {
            return None;
        }
        let s = self.buf.get(self.pos..self.pos + len)?;
        self.pos += len;
        std::str::from_utf8(s).ok().map(str::to_owned)
    }
}

fn encode_sdk_heightmap(h: sdk_world::Heightmap) -> u8 {
    match h {
        sdk_world::Heightmap::WorldSurface => 0,
        sdk_world::Heightmap::MotionBlocking => 1,
        sdk_world::Heightmap::MotionBlockingNoLeaves => 2,
        sdk_world::Heightmap::OceanFloor => 3,
    }
}

fn decode_engine_heightmap(code: u8) -> Option<Heightmap> {
    match code {
        0 => Some(Heightmap::WorldSurface),
        1 => Some(Heightmap::MotionBlocking),
        2 => Some(Heightmap::MotionBlockingNoLeaves),
        3 => Some(Heightmap::OceanFloor),
        _ => None,
    }
}

fn encode_commands(commands: &[String]) -> Option<Vec<u8>> {
    if commands.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    out.push(KIND_COMMANDS);
    let take = commands.len().min(512);
    put_u32(&mut out, take as u32);
    for cmd in commands.iter().take(take) {
        put_str(&mut out, cmd);
    }
    (out.len() <= WIRE_CAP - 32).then_some(out)
}

fn encode_flying_speed(speed: Option<f32>) -> Vec<u8> {
    let mut out = Vec::with_capacity(6);
    out.push(KIND_FLYING_SPEED);
    match speed {
        Some(v) => {
            out.push(1);
            put_u32(&mut out, v.to_bits());
        }
        None => out.push(0),
    }
    out
}

fn encode_surface_req(
    tag: u32,
    columns: &[(i32, i32)],
    heightmap: sdk_world::Heightmap,
) -> Option<Vec<u8>> {
    if columns.len() > 65_536 {
        return None;
    }
    let mut out = Vec::with_capacity(10 + columns.len() * 8);
    out.push(KIND_SURFACE);
    put_u32(&mut out, tag);
    out.push(encode_sdk_heightmap(heightmap));
    put_u32(&mut out, columns.len() as u32);
    for &(x, z) in columns {
        put_i32(&mut out, x);
        put_i32(&mut out, z);
    }
    (out.len() <= WIRE_CAP - 32).then_some(out)
}

fn encode_columns_req(
    tag: u32,
    columns: &[(i32, i32)],
    heightmap: sdk_world::Heightmap,
    below: u32,
    above: u32,
    states: &[String],
) -> Option<Vec<u8>> {
    if columns.len() > 65_536 || states.len() > 256 {
        return None;
    }
    let mut out = Vec::with_capacity(22 + columns.len() * 8);
    if states.is_empty() {
        out.push(KIND_READ_COLUMNS);
    } else {
        out.push(KIND_READ_COLUMN_STATES);
    }
    put_u32(&mut out, tag);
    out.push(encode_sdk_heightmap(heightmap));
    put_u32(&mut out, below);
    put_u32(&mut out, above);
    put_u32(&mut out, columns.len() as u32);
    for &(x, z) in columns {
        put_i32(&mut out, x);
        put_i32(&mut out, z);
    }
    if !states.is_empty() {
        put_u32(&mut out, states.len() as u32);
        for st in states {
            put_str(&mut out, st);
        }
    }
    (out.len() <= WIRE_CAP - 32).then_some(out)
}

fn encode_edit_items(edit: &sdk_world::BlockEdit) -> Vec<Vec<u8>> {
    if edit.runs.is_empty() || edit.palette.len() > 65_535 || edit.filters.len() > 65_535 {
        return Vec::new();
    }
    let mut header = Vec::new();
    put_u32(&mut header, edit.palette.len() as u32);
    for p in &edit.palette {
        put_str(&mut header, p);
    }
    put_u32(&mut header, edit.filters.len() as u32);
    for f in &edit.filters {
        put_str(&mut header, f);
    }
    if header.len() + 64 > WIRE_CAP {
        return Vec::new();
    }
    // Chunk runs so each item stays comfortably under WIRE_CAP / 2.
    let max_runs_per_item = ((WIRE_CAP / 2).saturating_sub(header.len())) / 22;
    let step = max_runs_per_item.max(1);
    let mut items = Vec::new();
    for slice in edit.runs.chunks(step) {
        let mut out = Vec::with_capacity(5 + header.len() + slice.len() * 20);
        out.push(if slice.len() == edit.runs.len() {
            KIND_EDIT_WHOLE
        } else {
            KIND_EDIT_PACKED
        });
        out.extend_from_slice(&header);
        put_u32(&mut out, slice.len() as u32);
        for r in slice {
            put_i32(&mut out, r.x);
            put_i32(&mut out, r.z);
            put_i32(&mut out, r.y);
            put_u32(&mut out, r.height);
            put_u16(&mut out, r.block.min(u32::from(u16::MAX)) as u16);
            match r.surface {
                None => out.push(0xFF),
                Some(h) => out.push(encode_sdk_heightmap(h)),
            }
            match r.only {
                None => put_u16(&mut out, u16::MAX),
                Some(f) => put_u16(&mut out, f.min(65_534) as u16),
            }
        }
        items.push(out);
    }
    items
}

fn flush_client_work(game: &mut Game<'_>, rt: &mut ClientRuntime) {
    let is_remote = game.server_address().is_some();
    while !rt.pending_items.is_empty() && rt.in_flight.len() < WINDOW {
        if is_remote && rt.remote_budget == 0 {
            break;
        }
        let max_batch_bytes = if is_remote {
            (rt.remote_budget * FRAG_CHUNK).min(WIRE_CAP / 2)
        } else {
            WIRE_CAP / 2
        };
        if is_remote
            && let Some(front) = rt.pending_items.first()
            && 17 + front.len() > rt.remote_budget * FRAG_CHUNK
        {
            break;
        }
        let seq = rt.next_seq;
        let mut batch = Vec::new();
        batch.push(KIND_BATCH_HEADER);
        put_u64(&mut batch, rt.epoch);
        put_u64(&mut batch, seq);

        let mut count = 0usize;
        while let Some(front) = rt.pending_items.first() {
            if count > 0
                && batch.len() + front.len() > max_batch_bytes.max(17 + front.len()).min(WIRE_CAP)
            {
                break;
            }
            if is_remote && count > 0 && batch.len() + front.len() > max_batch_bytes {
                break;
            }
            let item = rt.pending_items.remove(0);
            batch.extend_from_slice(&item);
            count += 1;
            if batch.len() >= max_batch_bytes {
                break;
            }
        }
        if count == 0 {
            break;
        }
        rt.next_seq = rt.next_seq.wrapping_add(1);
        if is_remote {
            let used = batch.len().div_ceil(FRAG_CHUNK).max(1);
            rt.remote_budget = rt.remote_budget.saturating_sub(used);
        }
        send_work_batch(game, &mut rt.frag_next_id, &batch);
        rt.in_flight.push_back(InFlightBatch {
            seq,
            bytes: batch,
            sent_at: Instant::now(),
        });
    }
}

fn resend_stale_work(game: &mut Game<'_>, rt: &mut ClientRuntime) {
    let is_remote = game.server_address().is_some();
    let now = Instant::now();
    let mut to_resend = Vec::new();
    for entry in &mut rt.in_flight {
        if now.duration_since(entry.sent_at) >= RESEND_AFTER {
            let needed = entry.bytes.len().div_ceil(FRAG_CHUNK).max(1);
            if is_remote && needed > rt.remote_budget {
                break;
            }
            if is_remote {
                rt.remote_budget = rt.remote_budget.saturating_sub(needed);
            }
            entry.sent_at = now;
            to_resend.push(entry.bytes.clone());
        }
    }
    for bytes in to_resend {
        send_work_batch(game, &mut rt.frag_next_id, &bytes);
    }
}

fn send_work_batch(game: &mut Game<'_>, frag_id: &mut u32, bytes: &[u8]) {
    let copy = bytes.to_vec();
    if game.orbital_execute_on_integrated(move |srv| {
        let owner = srv.orbital_serving_owner().unwrap_or(0);
        let answers = server_process_work(srv, owner, &copy);
        if !answers.is_empty()
            && let Ok(mut q) = local_answers().lock()
        {
            q.extend(answers);
        }
    }) {
        return;
    }
    if game.server_address().is_some() {
        if bytes.len() <= FRAG_CHUNK {
            let _ = game.native_net_send_to_server(WORK_CHANNEL, bytes);
        } else {
            let chunks: Vec<&[u8]> = bytes.chunks(FRAG_CHUNK).collect();
            if chunks.len() <= usize::from(MAX_FRAGS) {
                let id = *frag_id;
                *frag_id = frag_id.wrapping_add(1).max(1);
                let total = chunks.len() as u16;
                for (idx, part) in chunks.into_iter().enumerate() {
                    let mut frame = Vec::with_capacity(8 + part.len());
                    put_u32(&mut frame, id);
                    put_u16(&mut frame, idx as u16);
                    put_u16(&mut frame, total);
                    frame.extend_from_slice(part);
                    if game
                        .native_net_send_to_server(WORK_FRAG_CHANNEL, &frame)
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
        return;
    }
    // Standalone non-integrated / non-remote fallback (e.g. unit test Game).
    let answers = server_process_work(game, 0, bytes);
    if !answers.is_empty()
        && let Ok(mut q) = local_answers().lock()
    {
        q.extend(answers);
    }
}

fn drain_local_answers(rt: &mut ClientRuntime) {
    let items = local_answers()
        .lock()
        .map(|mut q| std::mem::take(&mut *q))
        .unwrap_or_default();
    for bytes in items {
        client_handle_answer(rt, &bytes);
    }
}

pub fn net_from_server(game: &mut Game<'_>, channel: &str, data: &[u8]) {
    if !game.native_window() {
        return;
    }
    if channel == ANSWER_CHANNEL {
        CLIENT.with(|cell| client_handle_answer(&mut cell.borrow_mut(), data));
    } else if channel == ANSWER_FRAG_CHANNEL {
        CLIENT.with(|cell| {
            let mut rt = cell.borrow_mut();
            if let Some(full) = push_frag_single(&mut rt.answer_frags, data) {
                client_handle_answer(&mut rt, &full);
            }
        });
    }
}

fn client_handle_answer(rt: &mut ClientRuntime, data: &[u8]) {
    let mut r = WireReader::new(data);
    while !r.is_empty() {
        let Some(kind) = r.u8() else { break };
        match kind {
            KIND_ANSWER_ACK => {
                let (Some(epoch), Some(ack)) = (r.u64(), r.u64()) else {
                    break;
                };
                if epoch == rt.epoch {
                    while rt.in_flight.front().is_some_and(|b| b.seq <= ack) {
                        rt.in_flight.pop_front();
                    }
                }
            }
            KIND_ANSWER_SURFACE => {
                let (Some(tag), Some(len)) = (r.u32(), r.u32()) else {
                    break;
                };
                if len as usize > 65_536 {
                    break;
                }
                let mut heights = Vec::with_capacity(len as usize);
                let mut ok = true;
                for _ in 0..len {
                    match r.u8() {
                        Some(0) => heights.push(None),
                        Some(1) => match r.i32() {
                            Some(h) => heights.push(Some(h)),
                            None => {
                                ok = false;
                                break;
                            }
                        },
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                __host::with(|s| {
                    s.surface.push(sdk_world::SurfaceHeights { tag, heights });
                });
            }
            KIND_ANSWER_COLUMNS => {
                let (Some(tag), Some(pal_len)) = (r.u32(), r.u32()) else {
                    break;
                };
                if pal_len as usize > 65_536 {
                    break;
                }
                let mut palette = Vec::with_capacity(pal_len as usize);
                let mut ok = true;
                for _ in 0..pal_len {
                    match r.str(512) {
                        Some(st) => palette.push(st),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                let Some(bases_len) = r.u32() else { break };
                if bases_len as usize > 65_536 {
                    break;
                }
                let mut bases = Vec::with_capacity(bases_len as usize);
                for _ in 0..bases_len {
                    match r.u8() {
                        Some(0) => bases.push(None),
                        Some(1) => match r.i32() {
                            Some(b) => bases.push(Some(b)),
                            None => {
                                ok = false;
                                break;
                            }
                        },
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                let Some(blocks_len) = r.u32() else { break };
                if blocks_len as usize > 524_288 {
                    break;
                }
                let mut blocks = Vec::with_capacity(blocks_len as usize);
                for _ in 0..blocks_len {
                    match r.u16() {
                        Some(b) => blocks.push(b),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                let Some(tints_len) = r.u32() else { break };
                if tints_len as usize > 196_608 {
                    break;
                }
                let mut tints = Vec::with_capacity(tints_len as usize);
                for _ in 0..tints_len {
                    match r.u32() {
                        Some(t) => tints.push(t),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                __host::with(|s| {
                    s.columns.push(sdk_world::ColumnBlocks {
                        tag,
                        palette,
                        bases,
                        blocks,
                        tints,
                    });
                });
            }
            _ => break,
        }
    }
}

fn push_frag_single(map: &mut HashMap<u32, FragAssembly>, data: &[u8]) -> Option<Vec<u8>> {
    let now = Instant::now();
    map.retain(|_, v| now.duration_since(v.started) < Duration::from_secs(15));
    let mut r = WireReader::new(data);
    let (id, idx, total) = (r.u32()?, r.u16()?, r.u16()?);
    if total == 0 || total > MAX_FRAGS || idx >= total || map.len() > 64 {
        return None;
    }
    let slice = data.get(r.pos..)?.to_vec();
    let entry = map.entry(id).or_insert_with(|| FragAssembly {
        total,
        parts: vec![None; total as usize],
        started: now,
    });
    if entry.total != total {
        map.remove(&id);
        return None;
    }
    entry.parts[idx as usize] = Some(slice);
    if entry.parts.iter().all(Option::is_some) {
        let done = map.remove(&id)?;
        let mut full = Vec::new();
        for p in done.parts.into_iter().flatten() {
            if full.len() + p.len() > WIRE_CAP + 1024 {
                return None;
            }
            full.extend_from_slice(&p);
        }
        Some(full)
    } else {
        None
    }
}

pub fn net_from_client(game: &mut Game<'_>, player: u128, channel: &str, data: &[u8]) {
    let payload = if channel == WORK_CHANNEL {
        Some(data.to_vec())
    } else if channel == WORK_FRAG_CHANNEL {
        let mut full = None;
        if let Ok(mut srv) = server_runtime().lock() {
            let now = Instant::now();
            srv.work_frags
                .retain(|_, v| now.duration_since(v.started) < Duration::from_secs(15));
            let mut r = WireReader::new(data);
            if let (Some(id), Some(idx), Some(total)) = (r.u32(), r.u16(), r.u16())
                && total > 0
                && total <= MAX_FRAGS
                && idx < total
                && srv.work_frags.len() <= 128
                && let Some(slice) = data.get(r.pos..)
            {
                let entry = srv
                    .work_frags
                    .entry((player, id))
                    .or_insert_with(|| FragAssembly {
                        total,
                        parts: vec![None; total as usize],
                        started: now,
                    });
                if entry.total == total {
                    entry.parts[idx as usize] = Some(slice.to_vec());
                    if entry.parts.iter().all(Option::is_some)
                        && let Some(done) = srv.work_frags.remove(&(player, id))
                    {
                        let mut out = Vec::new();
                        let mut ok = true;
                        for p in done.parts.into_iter().flatten() {
                            if out.len() + p.len() > WIRE_CAP + 1024 {
                                ok = false;
                                break;
                            }
                            out.extend_from_slice(&p);
                        }
                        if ok {
                            full = Some(out);
                        }
                    }
                } else {
                    srv.work_frags.remove(&(player, id));
                }
            }
        }
        full
    } else {
        None
    };

    let Some(bytes) = payload else {
        return;
    };
    let answers = server_process_work(game, player, &bytes);
    for ans in answers {
        send_answer_to_player(game, player, &ans);
    }
}

fn send_answer_to_player(game: &mut Game<'_>, player: u128, bytes: &[u8]) {
    if bytes.len() <= FRAG_CHUNK {
        if game
            .native_net_send_to_player(player, ANSWER_CHANNEL, bytes)
            .is_err()
            && let Ok(mut srv) = server_runtime().lock()
            && srv.pending_to_player.len() < 512
        {
            srv.pending_to_player
                .push_back((player, ANSWER_CHANNEL, bytes.to_vec()));
        }
        return;
    }
    let chunks: Vec<&[u8]> = bytes.chunks(FRAG_CHUNK).collect();
    if chunks.len() > usize::from(MAX_FRAGS) {
        return;
    }
    let id = server_runtime()
        .lock()
        .map(|mut s| {
            let cur = s.frag_next_id.max(1);
            s.frag_next_id = cur.wrapping_add(1).max(1);
            cur
        })
        .unwrap_or(1);
    let total = chunks.len() as u16;
    let mut queued = false;
    for (idx, part) in chunks.into_iter().enumerate() {
        let mut frame = Vec::with_capacity(8 + part.len());
        put_u32(&mut frame, id);
        put_u16(&mut frame, idx as u16);
        put_u16(&mut frame, total);
        frame.extend_from_slice(part);
        if queued
            || game
                .native_net_send_to_player(player, ANSWER_FRAG_CHANNEL, &frame)
                .is_err()
        {
            queued = true;
            if let Ok(mut srv) = server_runtime().lock()
                && srv.pending_to_player.len() < 512
            {
                srv.pending_to_player
                    .push_back((player, ANSWER_FRAG_CHANNEL, frame));
            }
        }
    }
}

fn server_process_work(game: &mut Game<'_>, player: u128, data: &[u8]) -> Vec<Vec<u8>> {
    if data.len() > WIRE_CAP + 1024 {
        return Vec::new();
    }
    let mut r = WireReader::new(data);
    let mut answers = Vec::new();

    if r.buf.first() == Some(&KIND_BATCH_HEADER) {
        let _ = r.u8();
        let (Some(epoch), Some(seq)) = (r.u64(), r.u64()) else {
            return answers;
        };
        let mut ack_only = false;
        let mut out_of_order = false;
        if let Ok(mut srv) = server_runtime().lock() {
            match srv.last_seen.get(&player).copied() {
                Some((seen_epoch, seen_seq)) if seen_epoch == epoch => {
                    if seq <= seen_seq {
                        ack_only = true;
                    } else if seq > seen_seq + 1 {
                        out_of_order = true;
                    } else {
                        srv.last_seen.insert(player, (epoch, seq));
                    }
                }
                _ if seq == 1 => {
                    srv.last_seen.insert(player, (epoch, 1));
                }
                _ => {
                    out_of_order = true;
                }
            }
            if ack_only || !out_of_order {
                let ack_seq = srv.last_seen.get(&player).map_or(seq, |&(_, s)| s);
                let mut ack = Vec::with_capacity(17);
                ack.push(KIND_ANSWER_ACK);
                put_u64(&mut ack, epoch);
                put_u64(&mut ack, ack_seq);
                answers.push(ack);
            }
        }
        if ack_only || out_of_order {
            return answers;
        }
    }

    while !r.is_empty() {
        let Some(kind) = r.u8() else { break };
        match kind {
            KIND_FLYING_SPEED => {
                let Some(flag) = r.u8() else { break };
                let speed = match flag {
                    0 => None,
                    1 => match r.f32() {
                        Some(v) => Some(v),
                        None => break,
                    },
                    _ => break,
                };
                if game
                    .orbital_in_player_level(player, 2, |g, _| {
                        g.orbital_set_player_flying_speed(player, speed);
                    })
                    .is_none()
                {
                    break;
                }
            }
            KIND_COMMANDS => {
                let Some(count) = r.u32() else { break };
                if count > 512 {
                    break;
                }
                let mut cmds = Vec::with_capacity(count as usize);
                let mut ok = true;
                for _ in 0..count {
                    match r.str(8192) {
                        Some(s) => cmds.push(s),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                let _ = game.orbital_in_player_level(player, 2, |g, dim| {
                    for cmd in &cmds {
                        g.orbital_server_run_command_as(player, dim, cmd);
                    }
                });
            }
            KIND_EDIT_WHOLE | KIND_EDIT_PACKED => {
                let Some(edit) = decode_edit(&mut r) else {
                    break;
                };
                let _ = game.orbital_in_player_level(player, 2, |g, dim| {
                    server_apply_or_queue_edit(g, dim, edit);
                });
            }
            KIND_SURFACE => {
                let (Some(tag), Some(h_code), Some(count)) = (r.u32(), r.u8(), r.u32()) else {
                    break;
                };
                let Some(hm) = decode_engine_heightmap(h_code) else {
                    break;
                };
                if count as usize > 65_536 {
                    break;
                }
                let mut cols = Vec::with_capacity(count as usize);
                let mut ok = true;
                for _ in 0..count {
                    match (r.i32(), r.i32()) {
                        (Some(x), Some(z)) => cols.push((x, z)),
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                if let Some(Ok(heights)) = game.orbital_in_player_level(player, 2, |g, dim| {
                    g.orbital_surface_heights_in(dim, &cols, hm)
                }) {
                    let mut ans = Vec::with_capacity(9 + heights.len() * 5);
                    ans.push(KIND_ANSWER_SURFACE);
                    put_u32(&mut ans, tag);
                    put_u32(&mut ans, heights.len() as u32);
                    for h in heights {
                        match h {
                            None => ans.push(0),
                            Some(v) => {
                                ans.push(1);
                                put_i32(&mut ans, v);
                            }
                        }
                    }
                    answers.push(ans);
                }
            }
            KIND_READ_COLUMNS | KIND_READ_COLUMN_STATES => {
                let (Some(tag), Some(h_code), Some(below), Some(above), Some(count)) =
                    (r.u32(), r.u8(), r.u32(), r.u32(), r.u32())
                else {
                    break;
                };
                let Some(hm) = decode_engine_heightmap(h_code) else {
                    break;
                };
                if count as usize > 65_536 || u64::from(below) + u64::from(above) > 1024 {
                    break;
                }
                let mut cols = Vec::with_capacity(count as usize);
                let mut ok = true;
                for _ in 0..count {
                    match (r.i32(), r.i32()) {
                        (Some(x), Some(z)) => cols.push((x, z)),
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                let mut states = Vec::new();
                if kind == KIND_READ_COLUMN_STATES {
                    let Some(st_len) = r.u32() else { break };
                    if st_len > 256 {
                        break;
                    }
                    states.reserve(st_len as usize);
                    for _ in 0..st_len {
                        match r.str(256) {
                            Some(st) => states.push(st),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if !ok {
                        break;
                    }
                }
                if let Some(Ok(out)) = game.orbital_in_player_level(player, 2, |g, dim| {
                    g.orbital_read_columns_in(dim, &cols, hm, (below, above), &states)
                }) {
                    let mut ans = Vec::with_capacity(
                        21 + out.blocks.len() * 2 + out.tints.len() * 4 + out.bases.len() * 5,
                    );
                    ans.push(KIND_ANSWER_COLUMNS);
                    put_u32(&mut ans, tag);
                    put_u32(&mut ans, out.palette.len() as u32);
                    for p in &out.palette {
                        put_str(&mut ans, p);
                    }
                    put_u32(&mut ans, out.bases.len() as u32);
                    for b in &out.bases {
                        match b {
                            None => ans.push(0),
                            Some(v) => {
                                ans.push(1);
                                put_i32(&mut ans, *v);
                            }
                        }
                    }
                    put_u32(&mut ans, out.blocks.len() as u32);
                    for &blk in &out.blocks {
                        put_u16(&mut ans, blk);
                    }
                    put_u32(&mut ans, out.tints.len() as u32);
                    for &t in &out.tints {
                        put_u32(&mut ans, t);
                    }
                    if ans.len() <= WIRE_CAP {
                        answers.push(ans);
                    }
                }
            }
            _ => break,
        }
    }
    answers
}

fn decode_edit(r: &mut WireReader<'_>) -> Option<OrbitalBlockEdit> {
    let pal_len = r.u32()? as usize;
    if pal_len > 65_535 {
        return None;
    }
    let mut palette = Vec::with_capacity(pal_len);
    for _ in 0..pal_len {
        palette.push(r.str(512)?);
    }
    let flt_len = r.u32()? as usize;
    if flt_len > 65_535 {
        return None;
    }
    let mut filters = Vec::with_capacity(flt_len);
    for _ in 0..flt_len {
        filters.push(r.str(512)?);
    }
    let run_len = r.u32()? as usize;
    if run_len > 262_144 {
        return None;
    }
    let mut runs = Vec::with_capacity(run_len);
    for _ in 0..run_len {
        let x = r.i32()?;
        let z = r.i32()?;
        let y = r.i32()?;
        let height = r.u32()?;
        let block = r.u16()?;
        let surface = match r.u8()? {
            0xFF => None,
            code => Some(decode_engine_heightmap(code)?),
        };
        let only = match r.u16()? {
            u16::MAX => None,
            idx => Some(u32::from(idx)),
        };
        runs.push(OrbitalBlockRun {
            x,
            z,
            y,
            height,
            block,
            surface,
            only,
        });
    }
    Some(OrbitalBlockEdit {
        palette,
        filters,
        runs,
    })
}

fn chunk_with_neighbours_ready(game: &Game<'_>, dim: &str, cx: i32, cz: i32) -> bool {
    game.orbital_chunk_loaded(dim, [cx, cz])
        && game.orbital_chunk_loaded(dim, [cx - 1, cz])
        && game.orbital_chunk_loaded(dim, [cx + 1, cz])
        && game.orbital_chunk_loaded(dim, [cx, cz - 1])
        && game.orbital_chunk_loaded(dim, [cx, cz + 1])
}

fn server_apply_or_queue_edit(game: &mut Game<'_>, dim: &str, edit: OrbitalBlockEdit) {
    let mut by_chunk: HashMap<(i32, i32), Vec<OrbitalBlockRun>> = HashMap::new();
    let mut order = Vec::new();
    for run in edit.runs {
        let key = (run.x >> 4, run.z >> 4);
        by_chunk
            .entry(key)
            .or_insert_with(|| {
                order.push(key);
                Vec::new()
            })
            .push(run);
    }

    let mut ready_runs = Vec::new();
    let mut to_force: Vec<(i32, i32)> = Vec::new();
    let now = Instant::now();
    if let Ok(mut srv) = server_runtime().lock() {
        for (cx, cz) in order {
            let Some(runs) = by_chunk.remove(&(cx, cz)) else {
                continue;
            };
            let already_queued = srv
                .waiting
                .iter()
                .any(|w| w.dimension == dim && w.cx == cx && w.cz == cz);
            if !already_queued && chunk_with_neighbours_ready(game, dim, cx, cz) {
                ready_runs.extend(runs);
            } else if srv.waiting.len() < 16_384 {
                srv.waiting.push_back(WaitingChunkEdit {
                    dimension: dim.to_owned(),
                    cx,
                    cz,
                    started: now,
                    edit: OrbitalBlockEdit {
                        palette: edit.palette.clone(),
                        filters: edit.filters.clone(),
                        runs,
                    },
                });
                for (fx, fz) in [
                    (cx, cz),
                    (cx - 1, cz),
                    (cx + 1, cz),
                    (cx, cz - 1),
                    (cx, cz + 1),
                ] {
                    if srv.forced_chunks.len() < 4096
                        && srv.forced_chunks.insert((dim.to_owned(), fx, fz))
                    {
                        to_force.push((fx, fz));
                    }
                }
            }
        }
    }

    for (fx, fz) in to_force {
        let _ = game.orbital_force_chunk(dim, [fx, fz], true);
    }

    if !ready_runs.is_empty() {
        let ready = OrbitalBlockEdit {
            palette: edit.palette,
            filters: edit.filters,
            runs: ready_runs,
        };
        if let Err(err) = game.orbital_apply_edit_in(dim, &ready) {
            log::warn!("[orbital] edit-blocks failed: {err}");
        }
    }
}

pub fn level_tick_post(game: &mut Game<'_>, dimension: &str) {
    if dimension == "minecraft:overworld" {
        let pending = server_runtime()
            .lock()
            .map(|mut s| std::mem::take(&mut s.pending_to_player))
            .unwrap_or_default();
        if !pending.is_empty() {
            let mut rest = VecDeque::new();
            for (player, ch, frame) in pending {
                if game.native_net_send_to_player(player, ch, &frame).is_err() && rest.len() < 512 {
                    rest.push_back((player, ch, frame));
                }
            }
            if !rest.is_empty()
                && let Ok(mut srv) = server_runtime().lock()
            {
                for item in rest.into_iter().rev() {
                    srv.pending_to_player.push_front(item);
                }
            }
        }
    }

    let now = Instant::now();
    let (ready, unforce) = {
        let Ok(mut srv) = server_runtime().lock() else {
            return;
        };
        if srv.waiting.is_empty() && srv.forced_chunks.is_empty() {
            return;
        }
        let mut to_apply = Vec::new();
        let mut kept = VecDeque::with_capacity(srv.waiting.len());
        let mut blocked_chunks: std::collections::HashSet<(i32, i32)> =
            std::collections::HashSet::new();
        while let Some(item) = srv.waiting.pop_front() {
            if item.dimension != dimension {
                kept.push_back(item);
                continue;
            }
            let age = now.duration_since(item.started);
            if age >= WAIT_MOST {
                continue;
            }
            let key = (item.cx, item.cz);
            if blocked_chunks.contains(&key) || to_apply.len() >= WAIT_PER_TICK {
                blocked_chunks.insert(key);
                kept.push_back(item);
                continue;
            }
            let ok = if age >= WAIT_NEIGHBOURS {
                game.orbital_chunk_loaded(dimension, [item.cx, item.cz])
            } else {
                chunk_with_neighbours_ready(game, dimension, item.cx, item.cz)
            };
            if ok {
                to_apply.push(item.edit);
            } else {
                blocked_chunks.insert(key);
                kept.push_back(item);
            }
        }
        srv.waiting = kept;

        let mut needed: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        for w in &srv.waiting {
            if w.dimension == dimension {
                for c in [
                    (w.cx, w.cz),
                    (w.cx - 1, w.cz),
                    (w.cx + 1, w.cz),
                    (w.cx, w.cz - 1),
                    (w.cx, w.cz + 1),
                ] {
                    needed.insert(c);
                }
            }
        }
        let mut released = Vec::new();
        srv.forced_chunks.retain(|(d, cx, cz)| {
            if d == dimension && !needed.contains(&(*cx, *cz)) {
                released.push((*cx, *cz));
                false
            } else {
                true
            }
        });
        (to_apply, released)
    };

    for edit in ready {
        if let Err(err) = game.orbital_apply_edit_in(dimension, &edit) {
            log::warn!("[orbital] deferred edit-blocks failed: {err}");
        }
    }
    for (cx, cz) in unforce {
        let _ = game.orbital_force_chunk(dimension, [cx, cz], false);
    }
}
