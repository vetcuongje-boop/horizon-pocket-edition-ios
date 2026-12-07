// game-module-visibility: pub(crate)
//! Horizon PE: engine runtime helpers for Orbital Laser (carry, shift, bulk block edits and
//! column state reads, camera shake, backdrop blur, and zero-hitch sound pack installation).
use super::{Dim, Game, Screen};
use horizon_assets::resource_source::{Resource, ResourceSource};
use horizon_client::{
    block_edit::Run,
    command::{Reader, args::BlockInput, block},
    containers::BlockEntity,
    fast_hash::{FxHashMap, FxHashSet},
    hud::HudBatch,
    item_data::StackData,
    items::ItemStack,
    motion::{CarryState, MotionWorld},
    sound_events::SoundRegistry,
    sprint::Keys,
};
use horizon_core::{geometry::Vec3, nbt::Tag};
use horizon_world::registry::BlockStateId;
use mod_api::{
    Heightmap, Shake,
    world::mod_chunk_tickets::{ModTicket, TicketOwner},
};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

const SOUND_ZIP_URL: &str =
    "https://github.com/Stink-O/orbital-laser/releases/download/v0.5.20/orbital-laser-v0.5.20.zip";
const SOUND_ZIP_SHA256: &str = "c4efa3117720b67ec1696b7cbf34fc56892a380afef61b87a0dfa693ba9d2b8c";
const SOUND_FALLBACK_URL: &str =
    "https://codeload.github.com/Stink-O/orbital-laser/zip/refs/tags/v0.5.20";
const SOUND_PACK_DIR: &str = "orbital-sounds";
const SOUND_PACK_ENTRY: &str = "file/orbital-sounds";
const SOUND_PACK_STAMP: &str = ".orbital-sounds-0.5.20.ok";
const SOUND_MCMETA: &[u8] =
    br#"{"pack":{"pack_format":55,"supported_formats":[15,99],"description":"Orbital Laser v0.5.20 Sounds"}}"#;

#[derive(Clone, Debug)]
pub(crate) struct OrbitalBlockRun {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub height: u32,
    pub block: u16,
    pub surface: Option<Heightmap>,
    pub only: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct OrbitalBlockEdit {
    pub palette: Vec<String>,
    pub filters: Vec<String>,
    pub runs: Vec<OrbitalBlockRun>,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct OrbitalSurfaceHeights {
    pub tag: u32,
    pub heights: Vec<Option<i32>>,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct OrbitalColumnBlocks {
    pub tag: u32,
    pub palette: Vec<String>,
    pub bases: Vec<Option<i32>>,
    pub blocks: Vec<u16>,
    pub tints: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
struct CameraShake {
    jolts: Vec<(f64, f32, f32)>,
}

const SHAKE_DEGREES: [f32; 3] = [3.2, 3.6, 2.4];

impl CameraShake {
    fn add(&mut self, now: f64, strength: f32, seconds: f32) {
        self.jolts
            .retain(|&(start, secs, _)| now - start < f64::from(secs));
        if self.jolts.len() < 64 && seconds > 0.0 && strength > 0.0 {
            self.jolts.push((now, seconds, strength.clamp(0.0, 1.0)));
        }
    }

    fn trauma(&self, now: f64) -> f32 {
        let sum: f32 = self
            .jolts
            .iter()
            .map(|&(start, secs, strength)| {
                let u = ((now - start) as f32 / secs).clamp(0.0, 1.0);
                let left = strength * (1.0 - u) * (1.0 - u);
                if now >= start { left * left } else { 0.0 }
            })
            .sum();
        sum.sqrt().min(1.0)
    }

    fn angles(&self, now: f64) -> Option<[f32; 3]> {
        let amount = self.trauma(now).powi(2);
        if amount <= 0.0 {
            return None;
        }
        let t = now as f32;
        let slow = 1.0 - 0.35 * amount;
        let axis = |k: f32| {
            (shake_noise(t * 2.1 * slow + k * 17.3) * 0.55
                + shake_noise(t * 6.3 * slow + k * 31.7) * 0.35
                + shake_noise(t * 13.0 + k * 53.1) * 0.1)
                * 1.6
        };
        let [p, y, r] = SHAKE_DEGREES;
        Some([
            axis(0.0) * p * amount,
            axis(1.0) * y * amount,
            axis(2.0) * r * amount,
        ])
    }

    fn clear(&mut self) {
        self.jolts.clear();
    }
}

fn shake_noise(x: f32) -> f32 {
    let grad = |i: f32| {
        let h = (i * 127.1).sin() * 43_758.547;
        (h - h.floor()) * 2.0 - 1.0
    };
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = grad(i) * f;
    let b = grad(i + 1.0) * (f - 1.0);
    a + (b - a) * u
}

static SOUND_PROGRESS_BYTES: AtomicU64 = AtomicU64::new(0);

fn format_uuid_hyphenated(u: u128) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (u >> 96) as u32,
        ((u >> 80) & 0xffff) as u16,
        ((u >> 64) & 0xffff) as u16,
        ((u >> 48) & 0xffff) as u16,
        u & 0xffff_ffff_ffff,
    )
}

#[derive(Default)]
enum SoundPackJob {
    #[default]
    Idle,
    Running(Arc<Mutex<Option<Result<(ResourceSource, SoundRegistry), String>>>>),
    Ready,
    Failed,
}

#[derive(Default)]
struct OrbitalSupport {
    carry: Option<([f32; 3], f32)>,
    carry_refused: bool,
    carry_state: CarryState,
    carry_turn: f32,
    flying_want: Option<f32>,
    flying_was: Option<f32>,
    flying_sent: Option<u64>,
    dimension: Option<Dim>,
    blur: Option<f32>,
    shake: CameraShake,
    surface: Arc<Mutex<Vec<OrbitalSurfaceHeights>>>,
    columns: Arc<Mutex<Vec<OrbitalColumnBlocks>>>,
    sound_job: SoundPackJob,
    sound_generation: Option<ResourceSource>,
}

thread_local! {
    static ORBITAL_SUPPORT: RefCell<OrbitalSupport> = RefCell::new(OrbitalSupport::default());
    static ORBITAL_CONTENT_HMOD: RefCell<Option<&'static [u8]>> = const { RefCell::new(None) };
}

use super::mods::ModsState;

impl ModsState {
    /// Hook point called at the end of `ModsState::select` so `orbital` can register its
    /// embedded `orbital-content.hmod` before startup package installation seals.
    pub(crate) fn orbital_after_select(&mut self, game_dir: &Path) {
        let _ = game_dir;
        self.orbital_sync_selected();
    }

    /// Register Orbital's embedded `.hmod` (item definitions, sprites, translations, `sounds.json`)
    /// during startup `ModsState::select` when running a real game session.
    #[allow(dead_code)]
    pub(crate) fn orbital_register_content(&mut self, game_dir: &Path, bytes: &'static [u8]) {
        if cfg!(test) || game_dir != super::Game::game_dir() {
            return;
        }
        ORBITAL_CONTENT_HMOD.with_borrow_mut(|slot| *slot = Some(bytes));
        self.orbital_sync_selected();
    }

    /// Keep Orbital's embedded `.hmod` in `self.selected` across startup and resource-pack reloads.
    pub(crate) fn orbital_sync_selected(&mut self) {
        if cfg!(test) {
            return;
        }
        let Some(bytes) = ORBITAL_CONTENT_HMOD.with_borrow(|slot| *slot) else {
            return;
        };
        if self
            .selected
            .iter()
            .any(|p| p.package.manifest.id == "orbital")
        {
            return;
        }
        let cache = horizon_client::logging::cache_dir();
        if fs::create_dir_all(&cache).is_err() {
            return;
        }
        let path = cache.join("orbital-content-0.5.20.hmod");
        let needs_write = fs::metadata(&path)
            .map(|m| m.len() != bytes.len() as u64)
            .unwrap_or(true);
        if needs_write && fs::write(&path, bytes).is_err() {
            return;
        }
        let Ok(package) = horizon_mod_package::Package::read(&path) else {
            log::warn!("[orbital] embedded orbital-content.hmod could not be read");
            return;
        };
        let mut next: Vec<_> = self
            .selected
            .iter()
            .map(|p| horizon_mod_package::selection::SelectedPackage {
                path: p.path.clone(),
                package: horizon_mod_package::Package {
                    manifest: p.package.manifest.clone(),
                    icon: p.package.icon.clone(),
                    layouts: p.package.layouts.clone(),
                },
            })
            .collect();
        next.push(horizon_mod_package::selection::SelectedPackage { path, package });
        self.selected = next.into();
    }
}

#[allow(dead_code)]
impl Game<'_> {
    /// Queue a carry move and turn for this tick; returns whether the previous carry held.
    pub(crate) fn orbital_carry_player(&mut self, delta: [f32; 3], turn: f32) -> bool {
        ORBITAL_SUPPORT.with_borrow_mut(|s| {
            s.carry = Some((delta, turn));
            !s.carry_refused
        })
    }

    /// Whether the most recent carry held the player (not broken free by sneaking).
    pub(crate) fn orbital_carried(&self) -> bool {
        ORBITAL_SUPPORT.with_borrow(|s| !s.carry_refused)
    }

    /// Snapshot of the local player's position, look, health, food, dimension, and flying flag.
    pub(crate) fn orbital_player_snapshot(
        &self,
    ) -> Option<([f64; 3], [f32; 2], f32, u32, String, bool)> {
        let p = self.player.as_ref()?;
        Some((
            [p.position.x, p.position.y, p.position.z],
            [self.yaw, self.pitch],
            p.health.health(),
            p.health.food.food.max(0) as u32,
            self.dim.id().to_owned(),
            p.flying,
        ))
    }

    /// Currently held item in the player's selected slot for Orbital's SDK snapshot.
    pub(crate) fn orbital_held(
        &self,
    ) -> Option<(String, u32, u32, Option<String>, Option<String>)> {
        let slot = self.held_slot();
        let stack = self.stack_in(slot)?;
        let extra = stack.extra.as_deref();
        Some((
            stack.item.to_string(),
            stack.count,
            slot as u32,
            extra
                .and_then(|e| e.custom_name.as_ref())
                .map(horizon_client::snbt::to_snbt),
            extra
                .and_then(|e| e.other("minecraft:custom_data"))
                .map(horizon_client::snbt::to_snbt),
        ))
    }

    /// First block or LOD ground hit along the view ray up to 1024 blocks.
    pub(crate) fn orbital_view_hit(&self) -> Option<(f32, [i32; 3], [f64; 3], String)> {
        let (d, h) = self.view_hit()?;
        let block = mod_api::__private::block_key_id(h.block)?.to_owned();
        Some((d, [h.block_x, h.block_y, h.block_z], [h.x, h.y, h.z], block))
    }

    /// Poll `UseStart` (`true`) and `UseStop` (`false`) events for `mod_id`.
    pub(crate) fn orbital_poll_use(
        &mut self,
        mod_id: &str,
    ) -> Vec<(bool, String, u32, u32, Option<String>, Option<String>, u32)> {
        self.poll(mod_id)
            .into_iter()
            .filter_map(|e| match e {
                super::native_claimed_items::ModEvent::UseStart(item, ticks) => {
                    let id = mod_api::__private::item_key_id(item.id)?.to_owned();
                    Some((
                        true,
                        id,
                        item.count,
                        item.slot,
                        item.custom_name,
                        item.custom_data,
                        ticks,
                    ))
                }
                super::native_claimed_items::ModEvent::UseStop(item, ticks) => {
                    let id = mod_api::__private::item_key_id(item.id)?.to_owned();
                    Some((
                        false,
                        id,
                        item.count,
                        item.slot,
                        item.custom_name,
                        item.custom_data,
                        ticks,
                    ))
                }
                _ => None,
            })
            .collect()
    }

    /// Whether a server command came from the local world owner / console (not a remote LAN guest).
    pub(crate) fn orbital_is_owner_sender(&self) -> bool {
        if let Some(conn) = self.lan_acting {
            let sender = self
                .lan
                .as_ref()
                .and_then(|l| l.hub.guest(conn))
                .map(|g| g.uuid);
            if sender.is_none() || sender != self.serving.as_ref().map(|s| s.owner) {
                return false;
            }
        }
        true
    }

    /// Append a client-only chat line without re-entering mod chat hooks.
    pub(crate) fn orbital_chat_line(&mut self, line: horizon_client::text::Text) {
        let focused = self.screen == Screen::Chat;
        self.ui.chat.add(
            &self.gui.atlas,
            line,
            None,
            horizon_client::chat::ChatSource::Client,
            self.ticks,
            focused,
        );
    }

    /// Set a specific player's flying speed on the server half (`None` restores 0.05).
    pub(crate) fn orbital_set_player_flying_speed(&mut self, player: u128, speed: Option<f32>) {
        let s = speed
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map_or(0.05, |v| v.clamp(0.0, 50.0));
        if let Some(host) = self.lan.as_mut()
            && let Some(conn) = host
                .hub
                .guests
                .iter()
                .find(|g| g.uuid == player && g.placed)
                .map(|g| g.conn)
        {
            host.hub.set_flying_speed(conn, s);
        }
    }

    /// Read surface heights in `dimension` when it is the level being ticked.
    pub(crate) fn orbital_surface_heights_in(
        &self,
        dimension: &str,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
    ) -> Result<Vec<Option<i32>>, String> {
        if !self.native_level_open(dimension) {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        Ok(self.loaded_column_heights(columns, heightmap))
    }

    /// Whether the HUD is currently hidden (`F1` / hide GUI).
    pub(crate) fn orbital_hide_gui(&self) -> bool {
        self.ui.hide_gui
    }

    /// Whether mobile touch affordances should be shown on Orbital's screens.
    pub(crate) fn orbital_touch_ui(&self) -> bool {
        horizon_client::PHONE || self.input_mode == horizon_client::input_mode::InputMode::Touch
    }

    /// Borrow the GUI atlas for Orbital's vector and image drawing.
    pub(crate) fn orbital_gui_atlas(&self) -> &horizon_client::hud::HudAtlas {
        &self.gui.atlas
    }

    /// Current GUI `(width, height, scale)` metrics for Orbital's layout.
    pub(crate) fn orbital_gui_metrics(&self) -> (f32, f32, f32) {
        let size = self
            .renderer
            .as_ref()
            .map_or([1280, 720], |r| [r.config.width, r.config.height]);
        let b = HudBatch::new(size, self.settings.gui_scale_inputs());
        (b.width, b.height, b.scale)
    }

    /// Thread-safe text advance measurer matching `HudBatch::text_width` for the active GUI atlas.
    pub(crate) fn orbital_text_measurer(&self) -> (u64, Arc<dyn Fn(&str) -> f32>) {
        let rev = self.gui.atlas.revision;
        let mut ascii = [6.0f32; 128];
        let mut buf = [0u8; 4];
        for (i, slot) in ascii.iter_mut().enumerate() {
            if let Some(c) = char::from_u32(i as u32)
                && !c.is_control()
            {
                let s = c.encode_utf8(&mut buf);
                *slot = HudBatch::text_width(&self.gui.atlas, s);
            } else {
                *slot = 0.0;
            }
        }
        const EXTRA_CHARS: &[char] = &[
            '·', '—', '–', '×', '•', '…', '°', '±', '◀', '▶', '▲', '▼', '✓', '✕',
        ];
        let extras: Vec<(char, f32)> = EXTRA_CHARS
            .iter()
            .map(|&c| {
                let s = c.encode_utf8(&mut buf);
                (c, HudBatch::text_width(&self.gui.atlas, s))
            })
            .collect();
        let f = Arc::new(move |text: &str| -> f32 {
            let mut w = 0.0f32;
            let mut chars = text.chars();
            while let Some(c) = chars.next() {
                if c == '§' {
                    let _ = chars.next();
                    continue;
                }
                let code = c as u32;
                if code < 128 {
                    w += ascii[code as usize];
                } else if let Some(&(_, adv)) = extras.iter().find(|&&(ec, _)| ec == c) {
                    w += adv;
                } else {
                    w += 6.0;
                }
            }
            w.ceil()
        });
        (rev, f)
    }

    /// Current resource generation and block/texture sprite lookup closures for Orbital's shaders.
    #[allow(clippy::type_complexity)]
    pub(crate) fn orbital_sprite_callbacks(
        &self,
    ) -> (
        u64,
        Arc<dyn Fn(&[String]) -> Vec<Option<horizon_client::block_sprites::BlockSprites>>>,
        Arc<dyn Fn(&[String]) -> Vec<Option<horizon_client::block_sprites::SpriteRef>>>,
    ) {
        let version = self.pack.context.render.generation;
        let split = self
            .renderer
            .as_ref()
            .map_or(u32::MAX, |r| r.sprite_split());
        let ctx_b = self.pack.context.clone();
        let layers_b = self.pack.layer_names.clone();
        let blocks = Arc::new(move |names: &[String]| {
            let lookup = horizon_client::block_sprites::Lookup::new(&ctx_b, split, &layers_b);
            names.iter().map(|n| lookup.block(n)).collect()
        });
        let ctx_t = self.pack.context.clone();
        let layers_t = self.pack.layer_names.clone();
        let textures = Arc::new(move |names: &[String]| {
            let lookup = horizon_client::block_sprites::Lookup::new(&ctx_t, split, &layers_t);
            names.iter().map(|n| lookup.texture(n)).collect()
        });
        (version, blocks, textures)
    }

    /// Queue work directly onto the local integrated server thread when present.
    pub(crate) fn orbital_execute_on_integrated(
        &self,
        f: impl FnOnce(&mut Game<'_>) + Send + 'static,
    ) -> bool {
        if let Some(server) = &self.integrated {
            server.execute(f);
            true
        } else {
            false
        }
    }

    /// UUID of the local integrated world owner when running on the server thread.
    pub(crate) fn orbital_serving_owner(&self) -> Option<u128> {
        self.serving.as_ref().map(|s| s.owner)
    }

    /// Run `f` on the server with `player`'s dimension entered if `player` is online and
    /// meets `min_level` (or is the world owner).
    pub(crate) fn orbital_in_player_level<T>(
        &mut self,
        player: u128,
        min_level: u8,
        f: impl FnOnce(&mut Self, &str) -> T,
    ) -> Option<T> {
        let is_owner = self.serving.as_ref().is_some_and(|s| s.owner == player);
        let dim = if let Some(host) = self.lan.as_ref() {
            let g = host
                .hub
                .guests
                .iter()
                .find(|g| g.uuid == player && g.placed)?;
            let perm = self
                .native_server_players_old()
                .into_iter()
                .find(|p| p.uuid == player)
                .map_or(0, |p| p.permission);
            if !is_owner && perm < min_level {
                return None;
            }
            Dim::from_id(&g.dimension)
        } else {
            self.dim
        };
        let dim_id = dim.id().to_owned();
        let back = self.enter_command_level(dim);
        let out = f(self, &dim_id);
        if let Some(back) = back {
            self.enter_command_level(back);
        }
        Some(out)
    }

    /// Run a single command on the server as `player` in `dim`, converting `forceload` into
    /// transient non-saved mod chunk tickets.
    pub(crate) fn orbital_server_run_command_as(&mut self, player: u128, dim: &str, raw: &str) {
        let line = raw.trim_start_matches('/');
        if self.orbital_try_forceload(dim, line) {
            return;
        }
        if self.lan.is_some() {
            let who = format_uuid_hyphenated(player);
            self.native_run_command(&format!("execute as {who} at @s run {line}"));
        } else {
            self.native_run_command(line);
        }
    }

    /// Push the local player, routing into the carry throw while a carry holds them.
    pub(crate) fn orbital_push_player(&mut self, [x, y, z]: [f32; 3]) {
        let held = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            if s.carry_state.holding() {
                s.carry_state
                    .push(Vec3::new(f64::from(x), f64::from(y), f64::from(z)));
                true
            } else {
                false
            }
        });
        if held {
            return;
        }
        if let Some(p) = self.player.as_mut()
            && !p.spectator
        {
            p.velocity = Vec3::new(
                p.velocity.x + f64::from(x),
                p.velocity.y + f64::from(y),
                p.velocity.z + f64::from(z),
            );
            if y > 0.0 {
                p.ground.on_ground = false;
            }
        }
    }

    /// Shift the local player immediately and sync the shift to singleplayer's server thread.
    pub(crate) fn orbital_shift_player(&mut self, delta: [f64; 3]) {
        let Some(p) = self.player.as_mut() else {
            return;
        };
        if p.spectator || self.riding.is_some() {
            return;
        }
        let mut old = p.old_position;
        horizon_client::player_sync::shift(&mut p.position, &mut old, delta);
        p.old_position = old;
        if self.integrated.is_some() {
            self.send(horizon_protocol::packets::play::Serverbound::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: horizon_client::player_sync::SHIFT_CHANNEL.into(),
                    data: horizon_client::player_sync::shift_payload(delta),
                },
            ));
        }
    }

    /// Advance the local player's simulation tick, running `carry_step` when carried.
    pub(crate) fn orbital_player_tick(
        motion: &mut MotionWorld<'_, '_, '_>,
        keys: Keys,
        sprint_window: i32,
    ) -> horizon_client::Result<()> {
        let res: horizon_client::Result<bool> = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            let carry = s.carry.take();
            let delta =
                carry.map(|([x, y, z], _)| Vec3::new(f64::from(x), f64::from(y), f64::from(z)));
            let held = motion.carry_step(keys, delta, &mut s.carry_state)?;
            s.carry_refused = carry.is_some() && !held;
            s.carry_turn = carry.filter(|_| held).map_or(0.0, |(_, turn)| turn);
            Ok(held)
        });
        let held = res?;
        if !held {
            motion.controlled_simulation_tick_with_sprint_window(keys, sprint_window)?;
        }
        Ok(())
    }

    /// Spread carry yaw turn smoothly across frames.
    pub(crate) fn orbital_carry_look(&mut self, seconds: f32) {
        let turn = ORBITAL_SUPPORT.with_borrow(|s| s.carry_turn);
        if turn != 0.0 && self.screen == Screen::Playing && self.player.is_some() {
            self.yaw += turn * seconds.min(0.1) * 20.0;
        }
    }

    /// Set the desired mod flying speed (`None` restores vanilla's 0.05).
    pub(crate) fn orbital_set_flying_speed(&mut self, speed: Option<f32>) {
        ORBITAL_SUPPORT.with_borrow_mut(|s| {
            s.flying_want = speed.filter(|v| v.is_finite() && *v >= 0.0);
        });
    }

    /// Synchronize the desired mod flying speed with the integrated server / local player.
    pub(crate) fn orbital_sync_flying_speed(&mut self) {
        const VANILLA: f32 = 0.05;
        let ticks = self.ticks;
        let step = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            let want = s.flying_want;
            let was = std::mem::replace(&mut s.flying_was, want);
            if want.is_none() && was.is_none() {
                return None;
            }
            let changed = want != was;
            let waiting = s.flying_sent.is_some_and(|t| ticks < t + 20);
            Some((want, changed, waiting))
        });
        let Some((want, changed, waiting)) = step else {
            return;
        };
        let Some(player) = self.player.as_ref() else {
            return;
        };
        let speed = match want {
            Some(_) if player.spectator => return,
            Some(speed) => speed,
            None => VANILLA,
        };
        if !changed && (player.flying_speed == speed || waiting) {
            return;
        }
        ORBITAL_SUPPORT.with_borrow_mut(|s| s.flying_sent = Some(ticks));
        if let Some(server) = &self.integrated {
            server.execute(move |g| g.orbital_owner_flying_speed(speed));
        } else if self.remote.is_none()
            && let Some(player) = self.player.as_mut()
        {
            player.flying_speed = speed;
        }
    }

    fn orbital_owner_flying_speed(&mut self, speed: f32) {
        let Some(owner) = self.serving.as_ref().map(|s| s.owner) else {
            return;
        };
        let Some(host) = self.lan.as_mut() else {
            return;
        };
        if let Some(conn) = host
            .hub
            .guests
            .iter()
            .find(|g| g.uuid == owner && g.placed)
            .map(|g| g.conn)
        {
            host.hub.set_flying_speed(conn, speed);
        }
    }

    /// Add a camera shake jolt (`strength` 0..1, `seconds` > 0).
    pub(crate) fn orbital_shake(&mut self, strength: f32, seconds: f32) {
        let now = self.ticks as f64 / 20.0;
        ORBITAL_SUPPORT.with_borrow_mut(|s| s.shake.add(now, strength, seconds));
    }

    /// Apply Orbital's camera shake into `native_camera_shake`.
    pub(crate) fn orbital_apply_camera_shake(&self, partial: f32, shake: &mut Shake) {
        let now = (self.ticks as f64 + f64::from(partial)) / 20.0;
        if let Some([p, y, r]) = ORBITAL_SUPPORT.with_borrow(|s| s.shake.angles(now)) {
            shake.pitch += p;
            shake.yaw += y;
            shake.roll += r;
        }
    }

    /// Set Uplink's backdrop / linger blur radius (`None` clears).
    pub(crate) fn orbital_set_backdrop_blur(&mut self, radius: Option<f32>) {
        ORBITAL_SUPPORT.with_borrow_mut(|s| {
            s.blur = radius
                .filter(|r| r.is_finite() && *r >= 1.0)
                .map(|r| r.min(64.0));
        });
    }

    /// Apply Uplink's backdrop / linger blur into `native_menu_background`.
    pub(crate) fn orbital_apply_menu_blur(&self, radius: &mut Option<f32>) {
        if let Some(want) = ORBITAL_SUPPORT.with_borrow(|s| s.blur) {
            *radius = Some(radius.map_or(want, |cur| cur.max(want)));
        }
    }

    /// Clear view offset / warp / hold when the player changes dimensions.
    pub(crate) fn orbital_follow_dimension(&mut self) -> bool {
        let now = self.player.as_ref().map(|_| self.dim);
        let changed = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            let was = std::mem::replace(&mut s.dimension, now);
            was.is_some() && was != now
        });
        if changed {
            horizon_client_render::render_slots::clear_mod_render_state();
        }
        changed
    }

    /// Reset all world-scoped Orbital render and motion state when leaving a world.
    pub(crate) fn orbital_left_world(&mut self) {
        horizon_client_render::render_slots::clear_mod_render_state();
        ORBITAL_SUPPORT.with_borrow_mut(|s| {
            s.carry = None;
            s.carry_refused = false;
            s.carry_state = CarryState::default();
            s.carry_turn = 0.0;
            s.flying_want = None;
            s.flying_was = None;
            s.flying_sent = None;
            s.dimension = None;
            s.blur = None;
            s.shake.clear();
            if let Ok(mut q) = s.surface.lock() {
                q.clear();
            }
            if let Ok(mut q) = s.columns.lock() {
                q.clear();
            }
        });
    }

    /// Near and far (LOD) render distances in chunks.
    pub(crate) fn orbital_view_distances(&self) -> (u32, u32) {
        match &self.player {
            Some(_) => (
                self.streaming.radius.max(0) as u32,
                if self.lod.is_some() {
                    self.lod_distance()
                } else {
                    0
                },
            ),
            None => (0, 0),
        }
    }

    /// Draw an item icon into `batch` at `(x, y)` with optional `minecraft:item_model` override.
    pub(crate) fn orbital_draw_item_model(
        &self,
        batch: &mut HudBatch,
        item: &str,
        model: &str,
        x: f32,
        y: f32,
        scale: f32,
    ) {
        let mut stack = ItemStack::new(item, 1);
        if !model.is_empty() {
            let mut data = StackData::default();
            data.set_other("minecraft:item_model", Some(Tag::String(model.into())));
            stack.extra = Some(Box::new(data));
        }
        let start = batch.vertices.len();
        self.draw_item_model(batch, &stack, x, y);
        if (scale - 1.0).abs() > 1e-3 {
            batch.scale_since(start, x, y, scale, scale);
        }
    }

    /// Run commands silently at console permission in order on the world's authoritative thread.
    pub(crate) fn orbital_run_commands(&mut self, commands: Vec<String>) {
        if commands.is_empty() {
            return;
        }
        if let Some(server) = &self.integrated {
            server.execute(move |g| {
                g.in_owner_level(|g| g.orbital_exec_commands_here(&commands));
            });
            return;
        }
        if self.remote.is_some() {
            return;
        }
        self.orbital_exec_commands_here(&commands);
    }

    /// Hold or release a transient non-saved chunk ticket in `dimension` (`controller = u32::MAX`).
    pub(crate) fn orbital_force_chunk(
        &mut self,
        dimension: &str,
        chunk: [i32; 2],
        forced: bool,
    ) -> bool {
        const LIMIT: i32 = 30_000_000 >> 4;
        if !chunk.iter().all(|c| (-LIMIT..LIMIT).contains(c)) {
            return false;
        }
        let ticket = ModTicket {
            controller: u32::MAX,
            owner: TicketOwner::Block([chunk[0], 0, chunk[1]]),
            chunk: (chunk[0], chunk[1]),
            natural_spawning: false,
        };
        let streaming = if dimension == self.dim.id() {
            &mut self.streaming
        } else if let Some(streaming) = self.levels.parked_streaming_of_mut(dimension) {
            streaming
        } else {
            return false;
        };
        streaming.set_mod_forced(ticket, forced)
    }

    /// Whether `chunk` is currently loaded in the authoritative level `dimension` being ticked.
    pub(crate) fn orbital_chunk_loaded(&self, dimension: &str, chunk: [i32; 2]) -> bool {
        self.native_level_open(dimension) && self.world.chunks.contains_key(&(chunk[0], chunk[1]))
    }

    /// Apply a bulk block edit in `dimension` when it is the authoritative level being ticked.
    pub(crate) fn orbital_apply_edit_in(
        &mut self,
        dimension: &str,
        edit: &OrbitalBlockEdit,
    ) -> Result<u64, String> {
        if !self.native_level_open(dimension) {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        self.orbital_apply_edit_here(edit)
    }

    /// Read columns and optional full property states in `dimension` when it is being ticked.
    pub(crate) fn orbital_read_columns_in(
        &self,
        dimension: &str,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
        span: (u32, u32),
        states: &[String],
    ) -> Result<OrbitalColumnBlocks, String> {
        if !self.native_level_open(dimension) {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        let per = span.0.saturating_add(span.1) as usize;
        if per == 0 || columns.len().saturating_mul(per) > (1 << 20) {
            return Err("column read span is empty or exceeds 1048576 blocks".into());
        }
        Ok(self.orbital_read_columns_here(columns, heightmap, span, states))
    }

    fn orbital_try_forceload(&mut self, dimension: &str, line: &str) -> bool {
        let (dim, rest) = match line.strip_prefix("execute in ") {
            Some(r) => match r.split_once(" run ") {
                Some((d, rest)) => (d, rest),
                None => return false,
            },
            None => (dimension, line),
        };
        let w: Vec<&str> = rest.split_whitespace().collect();
        let hold = match w.as_slice() {
            ["forceload", "add", ..] => true,
            ["forceload", "remove", ..] => false,
            _ => return false,
        };
        let n: Vec<i32> = w[2..].iter().filter_map(|v| v.parse().ok()).collect();
        let (x0, z0, x1, z1) = match n.as_slice() {
            [x, z] if w.len() == 4 => (*x, *z, *x, *z),
            [a, b, c, d] if w.len() == 6 => (*a, *b, *c, *d),
            _ => return false,
        };
        let (cx0, cx1, cz0, cz1) = (
            x0.min(x1) >> 4,
            x0.max(x1) >> 4,
            z0.min(z1) >> 4,
            z0.max(z1) >> 4,
        );
        if i64::from(cx1 - cx0 + 1) * i64::from(cz1 - cz0 + 1) > 256 {
            return false;
        }
        for cx in cx0..=cx1 {
            for cz in cz0..=cz1 {
                self.orbital_force_chunk(dim, [cx, cz], hold);
            }
        }
        true
    }

    fn orbital_exec_commands_here(&mut self, commands: &[String]) {
        let dim = self.dim.id().to_owned();
        let owner = self
            .serving
            .as_ref()
            .map(|s| format_uuid_hyphenated(s.owner));
        for raw in commands {
            let line = raw.trim_start_matches('/');
            if self.orbital_try_forceload(&dim, line) {
                continue;
            }
            if let Some(who) = &owner {
                self.native_run_command(&format!("execute as {who} at @s run {line}"));
            } else {
                self.native_run_command(line);
            }
        }
    }

    /// Apply a bulk block edit in order with commands on the world's authoritative thread.
    pub(crate) fn orbital_edit_blocks(&mut self, edit: OrbitalBlockEdit) {
        if edit.runs.is_empty() {
            return;
        }
        if let Some(server) = &self.integrated {
            server.execute(move |g| {
                g.in_owner_level(|g| {
                    if let Err(e) = g.orbital_apply_edit_here(&edit) {
                        log::warn!("[orbital] edit-blocks left out: {e}");
                    }
                });
            });
            return;
        }
        if self.remote.is_some() {
            return;
        }
        if let Err(e) = self.orbital_apply_edit_here(&edit) {
            log::warn!("[orbital] edit-blocks left out: {e}");
        }
    }

    fn orbital_apply_edit_here(&mut self, edit: &OrbitalBlockEdit) -> Result<u64, String> {
        if edit.filters.len() > 65_536 {
            return Err("more than 65536 filters".into());
        }
        let parse = |name: &str, testing: bool| -> Result<BlockInput, String> {
            let mut reader = Reader::new(name);
            let b = block::parse(&mut reader, &self.ui.registries, testing)
                .map_err(|e| format!("{name:?}: {}", e.message.plain()))?;
            if reader.can_read() {
                return Err(format!("{name:?}: more after the block"));
            }
            Ok(b)
        };
        let mut palette = Vec::with_capacity(edit.palette.len());
        for name in &edit.palette {
            let b = parse(name, false)?;
            let state = self
                .block_state(&b)
                .map_err(|e| format!("{name:?}: {}", e.message.plain()))?;
            palette.push(state.0);
        }
        let filters = edit
            .filters
            .iter()
            .map(|f| parse(f, true))
            .collect::<Result<Vec<_>, _>>()?;
        let min_y = self.world.shape.min_y;
        let mut heights: FxHashMap<(i32, i32, u8), i32> = FxHashMap::default();
        let mut runs = Vec::with_capacity(edit.runs.len());
        for r in &edit.runs {
            if r.height == 0 {
                continue;
            }
            let Some(&state) = palette.get(r.block as usize) else {
                return Err(format!("palette index {} out of bounds", r.block));
            };
            if let Some(only) = r.only
                && only as usize >= filters.len()
            {
                return Err(format!("filter index {only} out of bounds"));
            }
            let base = match r.surface {
                None => i64::from(r.y),
                Some(h) => {
                    let key = (r.x, r.z, heightmap_code(h));
                    let top = *heights.entry(key).or_insert_with(|| {
                        self.loaded_column_heights(&[(r.x, r.z)], h)[0].unwrap_or(min_y)
                    });
                    i64::from(top) + i64::from(r.y)
                }
            };
            let clamp = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            runs.push(Run {
                x: r.x,
                z: r.z,
                y0: clamp(base),
                y1: clamp(base + i64::from(r.height) - 1),
                state,
                only: r.only.map(|f| f as u16),
            });
        }
        self.ensure_stateful_entity_table();
        let stateful = self.world.block_entities.stateful_entities();
        let registry = self.pack.assets.registry;
        let world_items = match &self.world_tables {
            Some(t) => &t.items,
            None => self.res.items(),
        };
        let tags = [&self.res.items().block_tags, &world_items.block_tags];
        let facts = self.res.facts();
        let watched = std::mem::take(&mut self.world.watched);
        let out = self.world.edit_runs(
            &runs,
            |f, s| {
                super::commands::block_input_matches(
                    registry,
                    tags,
                    &filters[f as usize],
                    BlockStateId(s),
                )
            },
            |s| {
                let f = facts.get(BlockStateId(s));
                watched.get(s as usize).copied().unwrap_or(false)
                    || f.block_entity
                    || stateful.get(s as usize).copied().unwrap_or(false)
                    || BlockEntity::for_block(&f.name).is_some()
            },
        );
        self.world.watched = watched;
        let mut none_entities: FxHashSet<u32> = FxHashSet::default();
        let mut removed_jukeboxes = Vec::new();
        for &((x, y, z), old, new) in &out.tracked {
            let watches = |id: u32| {
                self.world
                    .watched
                    .get(id as usize)
                    .copied()
                    .unwrap_or(false)
            };
            if watches(old) || watches(new) {
                self.world.watched_writes.push(((x, y, z), old, new));
            }
            self.world.block_entities.state_changed((x, y, z), old, new);
            let (was, now) = (
                self.res.facts().get(BlockStateId(old)).name.clone(),
                self.res.facts().get(BlockStateId(new)).name.clone(),
            );
            let fits = was == now
                && self
                    .world
                    .block_entities
                    .get(&(x, y, z))
                    .is_some_and(|e| e.fits(&now));
            if !fits {
                if was != now {
                    removed_jukeboxes.push([x, y, z]);
                }
                self.world.block_entities.remove(&(x, y, z));
                if !none_entities.contains(&new) {
                    match self.new_block_entity_for_state(BlockStateId(new)) {
                        Some(entity) => {
                            self.world.block_entities.insert((x, y, z), entity);
                        }
                        None => {
                            none_entities.insert(new);
                        }
                    }
                }
            }
        }
        for pos in removed_jukeboxes {
            self.jukebox_removed(pos);
        }
        Ok(out.changed)
    }

    /// Queue an asynchronous surface-height read on the world's authoritative thread.
    pub(crate) fn orbital_request_surface(
        &mut self,
        tag: u32,
        columns: Vec<(i32, i32)>,
        heightmap: Heightmap,
    ) {
        let answers = ORBITAL_SUPPORT.with_borrow(|s| s.surface.clone());
        let finish = move |heights: Vec<Option<i32>>| {
            if let Ok(mut q) = answers.lock() {
                q.push(OrbitalSurfaceHeights { tag, heights });
            }
        };
        if let Some(server) = &self.integrated {
            server.execute(move |g| {
                let heights = g.in_owner_level(|g| g.loaded_column_heights(&columns, heightmap));
                finish(heights);
            });
            return;
        }
        if self.remote.is_some() {
            finish(vec![None; columns.len()]);
            return;
        }
        finish(self.loaded_column_heights(&columns, heightmap));
    }

    /// Drain completed surface-height answers.
    pub(crate) fn orbital_take_surface(&self) -> Vec<OrbitalSurfaceHeights> {
        ORBITAL_SUPPORT.with_borrow(|s| {
            s.surface
                .lock()
                .map(|mut q| std::mem::take(&mut *q))
                .unwrap_or_default()
        })
    }

    /// Queue an asynchronous column block/state read on the world's authoritative thread.
    pub(crate) fn orbital_request_columns(
        &mut self,
        tag: u32,
        columns: Vec<(i32, i32)>,
        heightmap: Heightmap,
        span: (u32, u32),
        states: Vec<String>,
    ) {
        let answers = ORBITAL_SUPPORT.with_borrow(|s| s.columns.clone());
        let finish = move |mut block_cols: OrbitalColumnBlocks| {
            block_cols.tag = tag;
            if let Ok(mut q) = answers.lock() {
                q.push(block_cols);
            }
        };
        if let Some(server) = &self.integrated {
            server.execute(move |g| {
                let out = g.in_owner_level(|g| {
                    g.orbital_read_columns_here(&columns, heightmap, span, &states)
                });
                finish(out);
            });
            return;
        }
        if self.remote.is_some() {
            let per = span.0.saturating_add(span.1) as usize;
            finish(OrbitalColumnBlocks {
                tag,
                palette: Vec::new(),
                bases: vec![None; columns.len()],
                blocks: vec![0; columns.len().saturating_mul(per)],
                tints: vec![0; columns.len().saturating_mul(3)],
            });
            return;
        }
        finish(self.orbital_read_columns_here(&columns, heightmap, span, &states));
    }

    /// Drain completed column block/state answers.
    pub(crate) fn orbital_take_columns(&self) -> Vec<OrbitalColumnBlocks> {
        ORBITAL_SUPPORT.with_borrow(|s| {
            s.columns
                .lock()
                .map(|mut q| std::mem::take(&mut *q))
                .unwrap_or_default()
        })
    }

    fn orbital_read_columns_here(
        &self,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
        (below, above): (u32, u32),
        states: &[String],
    ) -> OrbitalColumnBlocks {
        let started = Instant::now();
        let whole: Vec<BlockInput> = states
            .iter()
            .filter_map(|name| {
                let mut reader = Reader::new(name);
                match block::parse(&mut reader, &self.ui.registries, true) {
                    Ok(b) if !reader.can_read() => Some(b),
                    _ => None,
                }
            })
            .collect();
        let registry = self.pack.assets.registry;
        let world_items = match &self.world_tables {
            Some(t) => &t.items,
            None => self.res.items(),
        };
        let tags = [&self.res.items().block_tags, &world_items.block_tags];
        let bases = self.loaded_column_heights(columns, heightmap);
        let per = below.saturating_add(above) as usize;
        if per == 0 || columns.len().saturating_mul(per) > (1 << 20) {
            return OrbitalColumnBlocks {
                tag: 0,
                palette: Vec::new(),
                bases: vec![None; columns.len()],
                blocks: Vec::new(),
                tints: vec![0; columns.len().saturating_mul(3)],
            };
        }
        let mut blocks = Vec::with_capacity(columns.len() * per);
        let mut palette: Vec<String> = Vec::new();
        let mut seen: FxHashMap<u32, u16> = FxHashMap::default();
        let facts = self.res.facts();
        let mut index = |s: BlockStateId| -> u16 {
            *seen.entry(s.0).or_insert_with(|| {
                let name = if whole
                    .iter()
                    .any(|b| super::commands::block_input_matches(registry, tags, b, s))
                {
                    self.state_string(s)
                } else {
                    facts.get(s).name.to_string()
                };
                let i = palette.iter().position(|n| *n == name).unwrap_or_else(|| {
                    palette.push(name);
                    palette.len() - 1
                });
                i as u16
            })
        };
        let min_y = self.world.shape.min_y;
        let top = min_y + self.world.shape.height - 1;
        let biomes = self.res.biomes();
        let mut tints = Vec::with_capacity(columns.len() * 3);
        for (&(x, z), base) in columns.iter().zip(&bases) {
            match base.and_then(|b| {
                self.world
                    .chunks
                    .get(&(x >> 4, z >> 4))
                    .map(|c| c.biome(x, b - 1, z))
            }) {
                Some(id) => {
                    let b = biomes.get(id);
                    tints.extend([
                        biomes.grass(id, f64::from(x), f64::from(z)),
                        b.foliage,
                        b.water,
                    ]);
                }
                None => tints.extend([0, 0, 0]),
            }
            match base {
                Some(b) => {
                    let y0 = b - below as i32;
                    for y in y0..y0 + per as i32 {
                        let s = if (min_y..=top).contains(&y) {
                            self.world.block(x, y, z)
                        } else {
                            self.world.air
                        };
                        blocks.push(index(s));
                    }
                }
                None => {
                    let air = index(self.world.air);
                    blocks.extend(std::iter::repeat_n(air, per));
                }
            }
        }
        let ms = started.elapsed().as_secs_f32() * 1000.0;
        if self.options.spikes.is_some_and(|threshold| ms > threshold) {
            log::info!(
                "Horizon: slow orbital column read {ms:.1} ms ({} columns)",
                columns.len()
            );
        }
        OrbitalColumnBlocks {
            tag: 0,
            palette,
            bases,
            blocks,
            tints,
        }
    }

    /// Human-readable status of Orbital's 84 MB sound pack for `Options > Mods`.
    pub(crate) fn orbital_sound_status(&self) -> String {
        let stamp = self
            .native_instance_dir()
            .join("resourcepacks")
            .join(SOUND_PACK_DIR)
            .join(SOUND_PACK_STAMP);
        ORBITAL_SUPPORT.with_borrow(|s| match &s.sound_job {
            SoundPackJob::Ready => "Installed (84 MB)".to_owned(),
            SoundPackJob::Running(_) => {
                let mb = SOUND_PROGRESS_BYTES.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0);
                if mb > 0.1 {
                    format!("Downloading ({mb:.1} / 84.5 MB)")
                } else {
                    "Downloading...".to_owned()
                }
            }
            SoundPackJob::Failed => {
                if stamp.is_file() {
                    "Installed (tap to reload)".to_owned()
                } else {
                    "Failed — tap to retry (84 MB)".to_owned()
                }
            }
            SoundPackJob::Idle => {
                if stamp.is_file() {
                    "Installed (84 MB)".to_owned()
                } else {
                    "Not downloaded — tap to download (84 MB)".to_owned()
                }
            }
        })
    }

    /// Start or retry downloading/loading Orbital's sound pack from `Options > Mods`.
    pub(crate) fn orbital_trigger_sound_pack(&mut self) {
        ORBITAL_SUPPORT.with_borrow_mut(|s| {
            if matches!(s.sound_job, SoundPackJob::Failed | SoundPackJob::Ready) {
                s.sound_job = SoundPackJob::Idle;
                s.sound_generation = None;
            }
        });
        self.orbital_poll_sound_pack();
    }

    /// Ensure Orbital's 84 MB sound pack is downloaded in the background and layered into `self.audio`
    /// without freezing or reloading textures.
    pub(crate) fn orbital_poll_sound_pack(&mut self) {
        if !self.native_window() {
            return;
        }
        let instance = self.native_instance_dir();
        let pack_dir = instance.join("resourcepacks").join(SOUND_PACK_DIR);
        let stamp = pack_dir.join(SOUND_PACK_STAMP);
        let base_source = self.pack.source.clone();

        let action = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            if matches!(s.sound_job, SoundPackJob::Ready)
                && s.sound_generation.as_ref() != Some(&base_source)
                && stamp.is_file()
            {
                s.sound_job = SoundPackJob::Idle;
            }
            match &s.sound_job {
                SoundPackJob::Ready | SoundPackJob::Failed => None,
                SoundPackJob::Idle => {
                    let slot = Arc::new(Mutex::new(None));
                    let slot_bg = slot.clone();
                    let pack_bg = pack_dir.clone();
                    let stamp_bg = stamp.clone();
                    let base_bg = base_source.clone();
                    s.sound_job = SoundPackJob::Running(slot);
                    std::thread::spawn(move || {
                        let res = prepare_sound_pack(&pack_bg, &stamp_bg, &base_bg);
                        if let Ok(mut out) = slot_bg.lock() {
                            *out = Some(res);
                        }
                    });
                    None
                }
                SoundPackJob::Running(slot) => slot.lock().ok().and_then(|mut g| g.take()),
            }
        });

        let Some(done) = action else {
            return;
        };
        match done {
            Ok((layered, registry)) => {
                self.audio.reload_with(&layered, registry);
                if !self
                    .settings
                    .resource_packs
                    .iter()
                    .any(|p| p == SOUND_PACK_ENTRY)
                {
                    self.settings.resource_packs.push(SOUND_PACK_ENTRY.into());
                    self.settings.save(&Self::options_path());
                }
                ORBITAL_SUPPORT.with_borrow_mut(|s| {
                    s.sound_generation = Some(base_source);
                    s.sound_job = SoundPackJob::Ready;
                });
                log::info!("[orbital] sound pack ready ({})", pack_dir.display());
            }
            Err(err) => {
                log::warn!("[orbital] sound pack unavailable: {err}");
                ORBITAL_SUPPORT.with_borrow_mut(|s| {
                    s.sound_job = SoundPackJob::Failed;
                });
            }
        }
    }
}

fn heightmap_code(h: Heightmap) -> u8 {
    if h == Heightmap::WorldSurface {
        0
    } else if h == Heightmap::MotionBlocking {
        1
    } else {
        2
    }
}

fn prepare_sound_pack(
    pack_dir: &Path,
    stamp: &Path,
    base_source: &ResourceSource,
) -> Result<(ResourceSource, SoundRegistry), String> {
    if !stamp.is_file() {
        download_and_extract_sounds(pack_dir, stamp)?;
    }
    let sounds_source = ResourceSource::directory(pack_dir.to_path_buf());
    let mut files: BTreeMap<String, Resource> = base_source
        .list("")
        .into_iter()
        .map(|name| (name.clone(), Resource::file(base_source.clone(), name)))
        .collect();
    for name in sounds_source.list("assets/orbital") {
        files.insert(name.clone(), Resource::file(sounds_source.clone(), name));
    }
    let layered = ResourceSource::indexed(files);
    let registry = SoundRegistry::load(&layered);
    Ok((layered, registry))
}

fn download_and_extract_sounds(pack_dir: &Path, stamp: &Path) -> Result<(), String> {
    let bytes = match fetch_release_zip() {
        Ok(b) => b,
        Err(primary_err) => {
            log::warn!(
                "[orbital] release zip download failed ({primary_err}); trying tag archive fallback"
            );
            fetch_url_bytes(SOUND_FALLBACK_URL, 160 * 1024 * 1024)?
        }
    };
    let tmp_dir = pack_dir.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("create {}: {e}", tmp_dir.display()))?;
    fs::write(tmp_dir.join("pack.mcmeta"), SOUND_MCMETA)
        .map_err(|e| format!("write pack.mcmeta: {e}"))?;

    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| format!("open orbital sound zip: {e}"))?;
    let mut extracted = 0usize;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| format!("zip entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Ok(raw_name) = entry.name() else {
            continue;
        };
        let name = raw_name.replace('\\', "/");
        let Some((_, rel)) = name.split_once("assets/orbital/") else {
            continue;
        };
        if !(rel == "sounds.json" || (rel.starts_with("sounds/") && rel.ends_with(".ogg"))) {
            continue;
        }
        if !horizon_assets::resource_source::stays_inside(rel) {
            continue;
        }
        let out_path: PathBuf = tmp_dir.join("assets/orbital").join(rel);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(32 * 1024 * 1024)
            .read_to_end(&mut buf)
            .map_err(|e| format!("read {rel}: {e}"))?;
        if rel.ends_with(".ogg") && !buf.starts_with(b"OggS") {
            return Err(format!("invalid ogg header in {rel}"));
        }
        fs::write(&out_path, &buf).map_err(|e| format!("write {}: {e}", out_path.display()))?;
        extracted += 1;
    }
    if extracted < 10 {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("archive contained only {extracted} sound files"));
    }
    fs::write(tmp_dir.join(SOUND_PACK_STAMP), b"0.5.20\n")
        .map_err(|e| format!("write stamp: {e}"))?;
    let _ = fs::remove_dir_all(pack_dir);
    if let Some(parent) = pack_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::rename(&tmp_dir, pack_dir).map_err(|e| format!("activate {}: {e}", pack_dir.display()))?;
    let _ = stamp;
    Ok(())
}

impl Game<'_> {
    /// Hook point called at the end of `draw_screen_with_post_hook` (after `batch.blur_at` and
    /// `ScreenEvent.Render.Post`) so Orbital's closing-wheel linger overlay stays sharp.
    pub(crate) fn orbital_after_screen_post(&self, batch: &mut horizon_client::hud::HudBatch) {
        let _ = batch;
    }

    /// Touch tap on Orbital's loaded-laser plate over the hotbar while holding `orbital:designator`
    /// opens the Uplink laser wheel directly on phones/tablets without needing a physical keyboard.
    #[allow(dead_code)]
    pub(crate) fn orbital_hud_touch(&mut self, size: [f32; 2], point: [f32; 2]) -> bool {
        let [w, h] = size;
        let [x, y] = point;
        if self.screen != super::Screen::Playing
            || self.title.is_some()
            || self.pause
            || self.ui.hide_gui
            || !self.native_on("orbital")
        {
            return false;
        }
        let holding_designator = self
            .held()
            .is_some_and(|s| self.native_input.claimant(&s.item) == Some("orbital"));
        if !holding_designator {
            return false;
        }
        let cx = w * 0.5;
        let on_plate = (cx - 86.0..=cx + 86.0).contains(&x) && (h - 104.0..=h - 60.0).contains(&y);
        let pill_x = (w - 64.0).max(6.0);
        let pill_y = (h - 46.0).max(6.0);
        let on_pill =
            (pill_x..=pill_x + 56.0).contains(&x) && (pill_y..=pill_y + 22.0).contains(&y);
        if on_plate || on_pill {
            let key = self.native_mod_key("orbital", "wheel", "key.keyboard.r");
            self.native_key(&key, true);
            self.native_key(&key, false);
            return true;
        }
        false
    }
}

fn fetch_release_zip() -> Result<Vec<u8>, String> {
    let bytes = fetch_url_bytes(SOUND_ZIP_URL, 160 * 1024 * 1024)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let got = format!("{:x}", hasher.finalize());
    if got != SOUND_ZIP_SHA256 {
        return Err(format!(
            "SHA-256 mismatch for orbital-laser-v0.5.20.zip: expected {SOUND_ZIP_SHA256}, got {got}"
        ));
    }
    Ok(bytes)
}

fn fetch_url_bytes(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    SOUND_PROGRESS_BYTES.store(0, Ordering::Relaxed);
    let response = ureq::get(url)
        .call()
        .map_err(|e| format!("GET {url}: {e}"))?;
    let mut reader = response.into_reader().take(max_bytes as u64 + 1);
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 65_536];
    loop {
        let n = reader
            .read(&mut chunk)
            .map_err(|e| format!("read {url}: {e}"))?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..n]);
        SOUND_PROGRESS_BYTES.store(bytes.len() as u64, Ordering::Relaxed);
        if bytes.len() > max_bytes {
            return Err(format!("{url} exceeded {max_bytes} bytes"));
        }
    }
    Ok(bytes)
}
