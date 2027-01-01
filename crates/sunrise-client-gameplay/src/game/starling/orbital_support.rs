// game-module-visibility: pub(crate)
//! Starling: engine runtime helpers for Orbital Laser (carry, shift, bulk block edits and
//! column state reads, camera shake, backdrop blur, and zero-hitch sound pack installation).
use crate::game::ClientGame;
use sunrise_gameplay_common::game::{Dim, Screen};
use sunrise_gameplay_common::game::native_hooks::base::BaseGameExt1 as _;
use sunrise_assets::resource_source::{Resource, ResourceSource};
use sunrise_client::{
    command::{Reader, args::BlockInput, block},
    fast_hash::{FxHashMap, FxHashSet},
    hud::HudBatch,
    item_data::StackData,
    items::ItemStack,
    motion::{CarryState, MotionWorld},
    sound_events::SoundRegistry,
    sprint::Keys,
};
use sunrise_core::{geometry::Vec3, nbt::Tag};
use sunrise_world::registry::BlockStateId;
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

// Starling: the edit shapes live on the shared game (`orbital_edit_common`): the
// server thread applies them there, this side queues them.
pub(crate) use sunrise_gameplay_common::game::orbital_edit_common::{
    OrbitalBlockEdit, OrbitalBlockRun, OrbitalColumnBlocks, OrbitalEditExt,
};

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct OrbitalSurfaceHeights {
    pub tag: u32,
    pub heights: Vec<Option<i32>>,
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

use sunrise_gameplay_common::game::mods::ModsState;

/// Orbital's hooks into `ModsState::select`: Sunrise's `ModsState` lives in
/// sunrise-gameplay-common, so these are trait methods, not an inherent impl.
/// (The `select` call site is in sunrise-gameplay-common, which cannot call
/// upward into this crate; see its TODO(sunrise-sync) at the end of `select`.)
pub(crate) trait OrbitalModsStateExt {
    /// Hook point called at the end of `ModsState::select` so `orbital` can register its
    /// embedded `orbital-content.hmod` before startup package installation seals.
    fn orbital_after_select(&mut self, game_dir: &Path);
    /// Register Orbital's embedded `.hmod` (item definitions, sprites, translations,
    /// `sounds.json`) during startup `ModsState::select` when running a real game session.
    fn orbital_register_content(&mut self, game_dir: &Path, bytes: &'static [u8]);
    /// Keep Orbital's embedded `.hmod` in `self.selected` across startup and resource-pack reloads.
    fn orbital_sync_selected(&mut self);
}

impl OrbitalModsStateExt for ModsState {
    /// Hook point called at the end of `ModsState::select` so `orbital` can register its
    /// embedded `orbital-content.hmod` before startup package installation seals.
    fn orbital_after_select(&mut self, game_dir: &Path) {
        let _ = game_dir;
        self.orbital_sync_selected();
    }

    /// Register Orbital's embedded `.hmod` (item definitions, sprites, translations, `sounds.json`)
    /// during startup `ModsState::select` when running a real game session.
    #[allow(dead_code)]
    fn orbital_register_content(&mut self, game_dir: &Path, bytes: &'static [u8]) {
        if cfg!(test) || game_dir != ClientGame::game_dir() {
            return;
        }
        ORBITAL_CONTENT_HMOD.with_borrow_mut(|slot| *slot = Some(bytes));
        self.orbital_sync_selected();
    }

    /// Keep Orbital's embedded `.hmod` in `self.selected` across startup and resource-pack reloads.
    fn orbital_sync_selected(&mut self) {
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
        let cache = sunrise_client::logging::cache_dir();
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
        let Ok(package) = sunrise_mod_package::Package::read(&path) else {
            log::warn!("[orbital] embedded orbital-content.hmod could not be read");
            return;
        };
        let mut next: Vec<_> = self
            .selected
            .iter()
            .map(|p| sunrise_mod_package::selection::SelectedPackage {
                path: p.path.clone(),
                package: sunrise_mod_package::Package {
                    manifest: p.package.manifest.clone(),
                    icon: p.package.icon.clone(),
                },
            })
            .collect();
        next.push(sunrise_mod_package::selection::SelectedPackage { path, package });
        self.selected = next.into();
    }
}

#[allow(dead_code)]
impl ClientGame<'_> {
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
        // Starling TODO(sunrise-sync): the local player's position/health now
        // live in the turn's body state, which this snapshot does not receive.
        None
    }

    /// Currently held item in the player's selected slot for Orbital's SDK snapshot.
pub(crate) fn orbital_held(
        &self,
    ) -> Option<(String, u32, u32, Option<String>, Option<String>)> {
        // Starling TODO(sunrise-sync): the held stack comes from the turn
        // (`CommonPlayer`), which this snapshot does not receive.
        None
    }

    /// First block or LOD ground hit along the view ray up to 1024 blocks.
 

    /// Poll `UseStart` (`true`) and `UseStop` (`false`) events for `mod_id`.
 

    /// Whether a server command came from the local world owner / console (not a remote LAN guest).
pub(crate) fn orbital_is_owner_sender(&self) -> bool {
        // Starling TODO(sunrise-sync): the LAN hub's guest list and the serving
        // owner moved in the sync; nothing calls this yet.
        false
    }

    /// Append a client-only chat line without re-entering mod chat hooks.
pub(crate) fn orbital_chat_line(&mut self, line: sunrise_client::text::Text) {
        // Starling TODO(sunrise-sync): the direct `UiState.chat.add` path moved;
        // the line joins the local chat through the turn instead.
        if let Some(mut lp) = self.here.take() {
            self.local_chat_line(
                &mut lp,
                line,
                None,
                sunrise_client::chat::ChatSource::Client,
            );
            self.here = Some(lp);
        }
    }

    /// Set a specific player's flying speed on the server half (`None` restores 0.05).
pub(crate) fn orbital_set_player_flying_speed(&mut self, player: u128, speed: Option<f32>) {
        // Starling TODO(sunrise-sync): the LAN hub's guest list moved in the sync;
        // per-player flying speed is not reachable from here yet.
        let _ = (player, speed);
    }

    /// Read surface heights in `dimension` when it is the level being ticked.
    pub(crate) fn orbital_surface_heights_in(
        &mut self,
        dimension: &str,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
    ) -> Result<Vec<Option<i32>>, String> {
        if !self.native_level_open(dimension) || self.here.is_none() {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        Ok(self.with_here(|g, turn| {
            g.loaded_column_heights(&turn.common.lv.world, columns, heightmap)
        }))
    }

    /// Whether the HUD is currently hidden (`F1` / hide GUI).
    pub(crate) fn orbital_hide_gui(&self) -> bool {
        self.client.chat_ui.hide_gui
    }

    /// Whether mobile touch affordances should be shown on Orbital's screens.
    pub(crate) fn orbital_touch_ui(&self) -> bool {
        sunrise_client::PHONE || self.client.input_mode == sunrise_client::input_mode::InputMode::Touch
    }

    /// Borrow the GUI atlas for Orbital's vector and image drawing.
    pub(crate) fn orbital_gui_atlas(&self) -> &sunrise_client::hud::HudAtlas {
        &self.client.gui.atlas
    }

    /// Current GUI `(width, height, scale)` metrics for Orbital's layout.
    pub(crate) fn orbital_gui_metrics(&self) -> (f32, f32, f32) {
        let size = self
            .client
            .renderer
            .0
            .as_ref()
            .map_or([1280, 720], |r| [r.config.width, r.config.height]);
        let b = HudBatch::new(size, self.client.settings.gui_scale_inputs());
        (b.width, b.height, b.scale)
    }

    /// Thread-safe text advance measurer matching `HudBatch::text_width` for the active GUI atlas.
    pub(crate) fn orbital_text_measurer(&self) -> (u64, Arc<dyn Fn(&str) -> f32>) {
        let rev = self.client.gui.atlas.revision;
        let mut ascii = [6.0f32; 128];
        let mut buf = [0u8; 4];
        for (i, slot) in ascii.iter_mut().enumerate() {
            if let Some(c) = char::from_u32(i as u32)
                && !c.is_control()
            {
                let s = c.encode_utf8(&mut buf);
                *slot = HudBatch::text_width(&self.client.gui.atlas, s);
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
                (c, HudBatch::text_width(&self.client.gui.atlas, s))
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
        Arc<dyn Fn(&[String]) -> Vec<Option<sunrise_client::block_sprites::BlockSprites>>>,
        Arc<dyn Fn(&[String]) -> Vec<Option<sunrise_client::block_sprites::SpriteRef>>>,
    ) {
        let version = self.client.client_pack.render.generation;
        let split = self
            .client
            .renderer
            .0
            .as_ref()
            .map_or(u32::MAX, |r| r.sprite_split());
        let ctx_b = self.client.client_pack.context.clone();
        let layers_b = self.client.client_pack.layer_names.clone();
        let blocks = Arc::new(move |names: &[String]| {
            let lookup = sunrise_client::block_sprites::Lookup::new(&ctx_b, split, &layers_b);
            names.iter().map(|n| lookup.block(n)).collect()
        });
        let ctx_t = self.client.client_pack.context.clone();
        let layers_t = self.client.client_pack.layer_names.clone();
        let textures = Arc::new(move |names: &[String]| {
            let lookup = sunrise_client::block_sprites::Lookup::new(&ctx_t, split, &layers_t);
            names.iter().map(|n| lookup.texture(n)).collect()
        });
        (version, blocks, textures)
    }

    /// Queue work directly onto the local integrated server thread when present.
    pub(crate) fn orbital_execute_on_integrated(
        &self,
        f: impl FnOnce(
                &mut sunrise_gameplay::game::ServerGame<'_>,
                &mut sunrise_gameplay::game::server_side::ServerTurn,
            ) + Send
            + 'static,
    ) -> bool {
        if let Some(server) = &self.client.integrated {
            server.execute(f);
            true
        } else {
            false
        }
    }

    /// UUID of the local integrated world owner when running on the server thread.
pub(crate) fn orbital_serving_owner(&self) -> Option<u128> {
        // Starling TODO(sunrise-sync): the serving owner moved with the LAN hub.
        None
    }

    /// Run `f` on the server with `player`'s dimension entered if `player` is online and
    /// meets `min_level` (or is the world owner).
pub(crate) fn orbital_in_player_level<T>(
        &mut self,
        _player: u128,
        _min_level: u8,
        _f: impl FnOnce(&mut Self, &str) -> T,
    ) -> Option<T> {
        // Starling TODO(sunrise-sync): entering a player's dimension needs the LAN
        // hub's guest list and the server's player table, which moved in the sync.
        None
    }

    /// Run a single command on the server as `player` in `dim`, converting `forceload` into
    /// transient non-saved mod chunk tickets.
    pub(crate) fn orbital_server_run_command_as(&mut self, player: u128, dim: &str, raw: &str) {
        let line = raw.trim_start_matches('/');
        if self.orbital_try_forceload(dim, line) {
            return;
        }
        // Starling TODO(sunrise-sync): running a command as a player needs the
        // client's command console, which has no Sunrise home yet.
        let _ = player;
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
        // Starling TODO(sunrise-sync): pushing the local player writes the turn's
        // body state, which this hook does not receive yet.
    }

    /// Shift the local player immediately and sync the shift to singleplayer's server thread.
pub(crate) fn orbital_shift_player(&mut self, delta: [f64; 3]) {
        // Starling TODO(sunrise-sync): shifting the local player writes the
        // turn's body state, which this hook does not receive yet.
        let _ = delta;
    }

    /// Advance the local player's simulation tick, running `carry_step` when carried.
    pub(crate) fn orbital_player_tick(
        motion: &mut MotionWorld<'_, '_, '_>,
        keys: Keys,
        sprint_window: i32,
    ) -> sunrise_client::Result<()> {
        let res: sunrise_client::Result<bool> = ORBITAL_SUPPORT.with_borrow_mut(|s| {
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
            // MH has no `MotionWorld::controlled_simulation_tick*` (pocket's wrapper
            // around the sprint tick); the player's own sprint tick is the same phase.
            motion.player.sprint_input_tick_with_window(keys, sprint_window)?;
        }
        Ok(())
    }

    /// Spread carry yaw turn smoothly across frames.
    pub(crate) fn orbital_carry_look(&mut self, seconds: f32) {
        let turn = ORBITAL_SUPPORT.with_borrow(|s| s.carry_turn);
        if turn != 0.0 && self.client.screen == Screen::Playing {
            if let Some(lp) = self.here.as_mut() {
                lp.common.pl.yaw += turn * seconds.min(0.1) * 20.0;
            }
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
        // Starling TODO(sunrise-sync): the local player's flying speed lives in
        // the turn's body state now, which this hook does not receive yet.
    }

fn orbital_owner_flying_speed(&mut self, speed: f32) {
        // Starling TODO(sunrise-sync): see `orbital_sync_flying_speed`.
        let _ = speed;
    }

    /// Add a camera shake jolt (`strength` 0..1, `seconds` > 0).
    pub(crate) fn orbital_shake(&mut self, strength: f32, seconds: f32) {
        let now = self.common.ticks as f64 / 20.0;
        ORBITAL_SUPPORT.with_borrow_mut(|s| s.shake.add(now, strength, seconds));
    }

    /// Apply Orbital's camera shake into `native_camera_shake`.
    pub(crate) fn orbital_apply_camera_shake(&self, partial: f32, shake: &mut Shake) {
        let now = (self.common.ticks as f64 + f64::from(partial)) / 20.0;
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


    /// The dimension of the turn being played, if any (Sunrise: `CommonLevel::dim`).
    fn orbital_dim(&self) -> Dim {
        self.here
            .as_ref()
            .map_or(Dim::Overworld, |lp| lp.common.lv.dim())
    }

    /// Starling TODO(sunrise-sync): whether `dimension` is the level being ticked.
    /// `ClientGame::native_level_open` before the sync; the level being played is the
    /// only one whose state is reachable here yet.
    fn native_level_open(&self, dimension: &str) -> bool {
        self.orbital_dim().id() == dimension
    }

    /// Starling TODO(sunrise-sync): the client's command console
    /// (`ClientGame::native_run_command` before the sync) has no Sunrise home yet, so
    /// commands routed here are not run.
    fn native_run_command(&mut self, _line: &str) {}

    /// Starling TODO(sunrise-sync): the stateful-entity table is computed on
    /// demand by Sunrise's `BlockEntities`; nothing to prepare.
    fn ensure_stateful_entity_table(&mut self) {}

    /// Whether native mod `id` is on, as the orbital touch plate asks: the mods
    /// state's own on/off (`BaseGameExt1::on`), the same answer the Mods page shows.
    pub(in crate::game) fn native_on(&self, id: &str) -> bool {
        self.on(id)
    }

    /// Clear view offset / warp / hold when the player changes dimensions.
    pub(crate) fn orbital_follow_dimension(&mut self) -> bool {
        let now = self.here.as_ref().map(|_| self.orbital_dim());
        let changed = ORBITAL_SUPPORT.with_borrow_mut(|s| {
            let was = std::mem::replace(&mut s.dimension, now);
            was.is_some() && was != now
        });
        if changed {
            sunrise_client_render::render_slots::clear_mod_render_state();
        }
        changed
    }

    /// Reset all world-scoped Orbital render and motion state when leaving a world.
    pub(crate) fn orbital_left_world(&mut self) {
        sunrise_client_render::render_slots::clear_mod_render_state();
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
        // Starling: the local player is the turn being played (`here`).
        if self.here.is_some() {
            (
                self.client.streaming.radius.max(0) as u32,
                if self.client.lod.is_some() {
                    self.lod_distance()
                } else {
                    0
                },
            )
        } else {
            (0, 0)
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
        if let Some(lp) = &self.here {
            self.draw_item_model(lp, batch, &stack, x, y, 0);
        }
        if (scale - 1.0).abs() > 1e-3 {
            batch.scale_since(start, x, y, scale, scale);
        }
    }

    /// Run commands silently at console permission in order on the world's authoritative thread.
    pub(crate) fn orbital_run_commands(&mut self, commands: Vec<String>) {
        if commands.is_empty() {
            return;
        }
        if self.client.integrated.is_some() {
            // The server thread's console, in order, at console permission
            // (`ControlRequest::ConsoleCommand`): the `execute` + `in_owner_level` +
            // `orbital_exec_commands_here` path this used needs the window-side console
            // hook Sunrise has no equivalent of. Forceload lines are held on this side
            // first, as before (filtered before the server is borrowed, so the forceload
            // check's `&mut self` does not fight the borrow).
            let dim = self.orbital_dim().id().to_owned();
            let mut lines = Vec::new();
            for raw in &commands {
                let line = raw.trim_start_matches('/').to_owned();
                if !self.orbital_try_forceload(&dim, &line) {
                    lines.push(line);
                }
            }
            if let Some(server) = &self.client.integrated {
                for line in lines {
                    let (reply, _rx) = std::sync::mpsc::sync_channel(1);
                    server.tell(sunrise_gameplay_common::game::owner_link::OwnerRequest::Control(
                        sunrise_gameplay_common::game::owner_link::ControlRequest::ConsoleCommand {
                            command: line,
                            reply,
                        },
                    ));
                }
            }
            return;
        }
        if self.client.remote.is_some() {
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
        // Starling TODO(sunrise-sync): parked levels' streaming is not reachable
        // from here yet; only the level being played can be force-loaded.
        let streaming = if dimension == self.orbital_dim().id() {
            &mut self.client.streaming
        } else {
            return false;
        };
        streaming.set_mod_forced(ticket, forced)
    }

    /// Whether `chunk` is currently loaded in the authoritative level `dimension` being ticked.
    pub(crate) fn orbital_chunk_loaded(&mut self, dimension: &str, chunk: [i32; 2]) -> bool {
        if !self.native_level_open(dimension) || self.here.is_none() {
            return false;
        }
        self.with_here(|_, turn| {
            turn.common.lv.world.chunks.contains_key(&(chunk[0], chunk[1]))
        })
    }

    /// Apply a bulk block edit in `dimension` when it is the authoritative level being ticked.
    pub(crate) fn orbital_apply_edit_in(
        &mut self,
        dimension: &str,
        edit: &OrbitalBlockEdit,
    ) -> Result<u64, String> {
        if !self.native_level_open(dimension) || self.here.is_none() {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        self.with_here(|g, turn| g.orbital_apply_edit_here(turn, edit, &mut Vec::new()))
    }

    /// Read columns and optional full property states in `dimension` when it is being ticked.
    pub(crate) fn orbital_read_columns_in(
        &mut self,
        dimension: &str,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
        span: (u32, u32),
        states: &[String],
    ) -> Result<OrbitalColumnBlocks, String> {
        if !self.native_level_open(dimension) || self.here.is_none() {
            return Err(format!("{dimension} is not the level being ticked"));
        }
        let per = span.0.saturating_add(span.1) as usize;
        if per == 0 || columns.len().saturating_mul(per) > (1 << 20) {
            return Err("column read span is empty or exceeds 1048576 blocks".into());
        }
        Ok(self.with_here(|g, turn| {
            g.orbital_read_columns_here(turn, columns, heightmap, span, states)
        }))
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
        let dim = self.orbital_dim().id().to_owned();
        // Starling TODO(sunrise-sync): the serving owner moved with the LAN hub.
        let owner: Option<String> = None;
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
        if let Some(server) = &self.client.integrated {
            server.execute(move |g, lp| {
                // `Err` when the owner's level isn't loaded: the edit is put off (the
                // caller retries on a later tick), never applied to another level.
                let mut removed = Vec::new();
                let _ = g.in_owner_level(lp, |g, lp| {
                    if let Err(e) = g.orbital_apply_edit_here(lp, &edit, &mut removed) {
                        log::warn!("[orbital] edit-blocks left out: {e}");
                    }
                    for pos in &removed {
                        g.jukebox_removed(lp, *pos);
                    }
                });
            });
            return;
        }
        if self.client.remote.is_some() {
            return;
        }
        if self.here.is_some()
            && let Err(e) =
                self.with_here(|g, turn| g.orbital_apply_edit_here(turn, &edit, &mut Vec::new()))
        {
            log::warn!("[orbital] edit-blocks left out: {e}");
        }
    }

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
        if let Some(server) = &self.client.integrated {
            server.execute(move |g, lp| {
                let heights = g.in_owner_level(lp, |g, lp| {
                    g.loaded_column_heights(&lp.common.lv.world, &columns, heightmap)
                })
                    .unwrap_or_else(|_| vec![None; columns.len()]);
                finish(heights);
            });
            return;
        }
        if self.client.remote.is_some() {
            finish(vec![None; columns.len()]);
            return;
        }
        if self.here.is_some() {
            finish(
                self.with_here(|g, turn| {
                    g.loaded_column_heights(&turn.common.lv.world, &columns, heightmap)
                }),
            );
        } else {
            finish(vec![None; columns.len()]);
        }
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
        if let Some(server) = &self.client.integrated {
            server.execute(move |g, lp| {
                let out = g
                    .in_owner_level(lp, |g, lp| {
                        g.orbital_read_columns_here(lp, &columns, heightmap, span, &states)
                    })
                    .unwrap_or_else(|_| {
                        let per = span.0.saturating_add(span.1) as usize;
                        OrbitalColumnBlocks {
                            tag: 0,
                            palette: Vec::new(),
                            bases: vec![None; columns.len()],
                            blocks: vec![0; columns.len().saturating_mul(per)],
                            tints: vec![0; columns.len().saturating_mul(3)],
                        }
                    });
                finish(out);
            });
            return;
        }
        if self.client.remote.is_some() {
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
        if self.here.is_some() {
            finish(
                self.with_here(|g, turn| {
                    g.orbital_read_columns_here(turn, &columns, heightmap, span, &states)
                }),
            );
        } else {
            let per = span.0.saturating_add(span.1) as usize;
            finish(OrbitalColumnBlocks {
                tag: 0,
                palette: Vec::new(),
                bases: vec![None; columns.len()],
                blocks: vec![0; columns.len().saturating_mul(per)],
                tints: vec![0; columns.len().saturating_mul(3)],
            });
        }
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

    pub(crate) fn orbital_sound_status(&self) -> String {
        let stamp = self
            .instance_dir()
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

    /// Ensure Orbital's 84 MB sound pack is downloaded in the background and layered into `self.client.audio`
    /// without freezing or reloading textures.
    pub(crate) fn orbital_poll_sound_pack(&mut self) {
        if !self.native_window() {
            return;
        }
        let instance = self.instance_dir();
        let pack_dir = instance.join("resourcepacks").join(SOUND_PACK_DIR);
        let stamp = pack_dir.join(SOUND_PACK_STAMP);
        let base_source = self
            .client
            .gui
            .source
            .clone()
            .unwrap_or_else(|| ResourceSource::indexed(Default::default()));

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
                self.client.audio.reload_with(&layered, registry);
                if !self
                    .client
                    .settings
                    .resource_packs
                    .iter()
                    .any(|p| p == SOUND_PACK_ENTRY)
                {
                    self.client.settings.resource_packs.push(SOUND_PACK_ENTRY.into());
                    self.client.settings.save(&Self::options_path());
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
        if !sunrise_assets::resource_source::stays_inside(rel) {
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

impl ClientGame<'_> {
    /// Hook point called at the end of `draw_screen_with_post_hook` (after `batch.blur_at` and
    /// `ScreenEvent.Render.Post`) so Orbital's closing-wheel linger overlay stays sharp.
    pub(crate) fn orbital_after_screen_post(&self, batch: &mut sunrise_client::hud::HudBatch) {
        let _ = batch;
    }

    /// Touch tap on Orbital's loaded-laser plate over the hotbar while holding `orbital:designator`
    /// opens the Uplink laser wheel directly on phones/tablets without needing a physical keyboard.
    #[allow(dead_code)]
pub(crate) fn orbital_hud_touch(&mut self, [w, h]: [f32; 2], [x, y]: [f32; 2]) -> bool {
        if self.client.screen != Screen::Playing
            || self.client.title.is_some()
            || self.common.pause
            || self.client.chat_ui.hide_gui
            || !self.native_on("orbital")
        {
            return false;
        }
        // Starling TODO(sunrise-sync): the held-item claim (`native_input`) and the
        // synthetic key press need the turn (lp), which this hook does not receive
        // yet (its caller is Android-only in Sunrise).
        let _ = (w, h, x, y);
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

// Starling: carried from the old client's command predicates (no Sunrise home yet):
/// BlockPredicateArgument test, against the registry and the block tags:
/// a `#tag` is looked up by its path in `tags[0]`, then by its whole id in
/// `tags[1]` (as `ClientGame::block_matches` reads them).
fn block_input_matches(
    registry: &sunrise_world::registry::BlockRegistry,
    tags: [&std::collections::HashMap<String, std::collections::HashSet<String>>; 2],
    b: &BlockInput,
    state: BlockStateId,
) -> bool {
    let Some(s) = registry.state(state) else {
        return false;
    };
    let name_ok = if b.tag {
        let tag = b.id.trim_start_matches("minecraft:");
        tags[0]
            .get(tag)
            .or_else(|| tags[1].get(&b.id))
            .is_some_and(|set| {
                set.contains(&s.name) || set.contains(s.name.trim_start_matches("minecraft:"))
            })
    } else {
        s.name == b.id
    };
    name_ok
        && b.properties
            .iter()
            .all(|(k, v)| s.properties.get(k) == Some(v))
}

