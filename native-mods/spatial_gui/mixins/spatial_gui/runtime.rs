// Spatial GUI (liqttt's Horizon port of tastytrash's Spatial-GUI, MIT) in
// the game: inventory and container screens as a 3D plane in the world, with
// smooth third-person over-the-shoulder camera transitions. The author's
// 0.1.1 `.hmod` did this from its own crate: its `mod_api` hooks (settings,
// a tick pose, screen opening/closing, the camera pose, the backdrop) and
// three `[[native.mixin]]` hooks (the HUD's head, a late HUD draw, the
// inventory drag). Here (Horizon PE) the plane maths is kept whole
// (spatial_math, spatial_transform), the hooks are this bundle's injections,
// and the settings are the mod's kept settings on its page in
// Options > Mods, set by touch.
//
// On a phone there is no mouse: the cursor is the touch pointer (a finger's
// press and drag move `game.cursor` and reach `inventory_drag_move` as a
// mouse's do), so the cursor mapping below is the finger's, unchanged.

use crate::game::spatial_math::{SpatialConfig, ViewMode, runtime};
use horizon_client::hud::{Blend, HudBatch, HudVertex};

pub(super) const ID: &str = "spatial_gui";
const NAME: &str = "Spatial GUI";
const VERSION: &str = "0.1.1";
/// The toggle key's name on the mod's page, and its default.
const TOGGLE_KEY: &str = "toggle";
const TOGGLE_DEFAULT: &str = "key.keyboard.f8";

fn vietnamese() -> bool {
    horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

// ---- settings ---------------------------------------------------------------

fn flag(game: &crate::game::Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key)
        .map_or(default, |v| v.trim() != "false")
}

fn number(game: &crate::game::Game<'_>, key: &str, default: f32, lo: f32, hi: f32) -> f32 {
    game.native_setting(ID, key)
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(default)
        .clamp(lo, hi)
}

/// The author's settings, read from the mod's kept settings (their defaults
/// and ranges are the `.hmod`'s registered ones).
fn config(game: &crate::game::Game<'_>) -> SpatialConfig {
    let d = SpatialConfig::default();
    SpatialConfig {
        enabled: flag(game, "enabled", d.enabled),
        view_mode: match game.native_setting(ID, "view_mode").as_deref() {
            Some("first") => ViewMode::FirstPerson,
            _ => ViewMode::ThirdPerson,
        },
        mirror_third_person: flag(game, "mirror_third_person", d.mirror_third_person),
        remove_backdrop: flag(game, "remove_backdrop", d.remove_backdrop),
        drop_shadow: flag(game, "drop_shadow", d.drop_shadow),
        subdivide: flag(game, "subdivide", d.subdivide),
        camera_distance: number(game, "camera_distance", d.camera_distance, 0.5, 6.0),
        camera_side_offset: number(game, "camera_side_offset", d.camera_side_offset, -4.0, 4.0),
        camera_height_offset: number(
            game,
            "camera_height_offset",
            d.camera_height_offset,
            -1.0,
            4.0,
        ),
        camera_orbit_yaw: d.camera_orbit_yaw,
        camera_target_pitch: d.camera_target_pitch,
        transition_ms: number(game, "transition_ms", d.transition_ms, 50.0, 1500.0),
        // Horizon PE: no pointer parallax. The pointer is a finger, and the
        // swing it fed made the plane swim under a drag (the screen shook
        // and drifted while it was worked); the plane now rests where it
        // opened, and only the camera's swing moves.
        parallax_yaw: 0.0,
        parallax_pitch: 0.0,
        screen_distance: number(game, "screen_distance", d.screen_distance, 0.5, 8.0),
        screen_side_offset: number(game, "screen_side_offset", d.screen_side_offset, -4.0, 4.0),
        screen_height_offset: number(
            game,
            "screen_height_offset",
            d.screen_height_offset,
            -3.0,
            3.0,
        ),
        screen_yaw_offset: number(game, "screen_yaw_offset", d.screen_yaw_offset, 0.0, 360.0),
        screen_pitch_offset: d.screen_pitch_offset,
        screen_scale: number(game, "screen_scale", d.screen_scale, 0.5, 8.0),
        fp_screen_distance: number(game, "fp_screen_distance", d.fp_screen_distance, 0.5, 5.0),
        fp_screen_scale: number(game, "fp_screen_scale", d.fp_screen_scale, 0.5, 6.0),
        fp_screen_yaw_offset: number(
            game,
            "fp_screen_yaw_offset",
            d.fp_screen_yaw_offset,
            120.0,
            240.0,
        ),
    }
}

fn sync_settings(game: &crate::game::Game<'_>) {
    if let Ok(mut rt) = runtime().lock() {
        rt.config = config(game);
    }
}

// ---- the author's hook work, on this fork's points ---------------------------

/// Clip the camera's path from the eye to `to` against the world's blocks
/// (the `.hmod`'s `level.clip` with `ClipBlock::Collider`, marched here):
/// the point 0.12 blocks before the first full-collision block, or `to`.
fn clip_camera(game: &crate::game::Game<'_>, from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if dist <= 1e-4 {
        return to;
    }
    let steps = (dist / 0.05).ceil() as i32;
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let p = [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t];
        let state = game.world.block(
            p[0].floor() as i32,
            p[1].floor() as i32,
            p[2].floor() as i32,
        );
        if !game.world.is_air(state) && game.res.facts().get(state).full_collision {
            let safe = ((dist * t - 0.12).max(0.0) / dist) as f32;
            return [
                from[0] + d[0] * safe as f64,
                from[1] + d[1] * safe as f64,
                from[2] + d[2] * safe as f64,
            ];
        }
    }
    to
}

/// Once a client tick: the settings are read again, and the player's eye
/// pose is kept for the camera's smooth interpolation (the `.hmod`'s
/// `client_tick_post`).
pub(super) fn tick(game: &mut crate::game::Game<'_>) {
    if !game.native_on(ID) {
        return;
    }
    sync_settings(game);
    let (Some(eye), Some(player)) = (game.eye_position(), game.player.as_ref()) else {
        return;
    };
    let height = player.dimensions.eye_height;
    if let Ok(mut rt) = runtime().lock() {
        rt.record_tick_pose(eye, height, [game.yaw, game.pitch]);
    }
}

/// The toggle key (F8 by default, or a touch button bound to it): Spatial
/// GUI on or off, kept as its `enabled` setting.
pub(super) fn key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_on(ID) {
        return;
    }
    if key != game.native_mod_key(ID, TOGGLE_KEY, TOGGLE_DEFAULT) {
        return;
    }
    let now = flag(game, "enabled", false);
    game.native_set_setting(ID, "enabled", if now { "false" } else { "true" });
}

/// The camera this frame is drawn from: while a container screen is open
/// the author's over-the-shoulder (or first-person) swing, and back again
/// when it closes (the `.hmod`'s `camera_pose`). The position swing is
/// Horizon PE's single player only, as the author's was: in a shared world
/// the camera stays at the player's eye and only the plane is drawn.
pub(super) fn camera_pose(
    game: &crate::game::Game<'_>,
    partial: f32,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    if !game.native_on(ID) {
        return;
    }
    sync_settings(game);
    let allow_tp = game.integrated.is_some() && game.server_address().is_none();
    let override_res = match runtime().lock() {
        Ok(mut rt) => rt.compute_camera_pose(
            partial,
            *position,
            *yaw,
            *pitch,
            game.camera_type,
            game.fov_degrees(partial, *position),
            allow_tp,
            |from, to| clip_camera(game, from, to),
        ),
        Err(_) => return,
    };
    if let Some((pos, new_yaw, new_pitch, desired_type)) = override_res {
        *position = pos;
        *yaw = new_yaw;
        *pitch = new_pitch;
        if desired_type != game.camera_type {
            game.requested_camera_type.set(Some(desired_type));
        }
    }
    // The frame's real camera, for the plane's projection (math::record_view).
    if let Ok(mut rt) = runtime().lock() {
        rt.record_view(*position, *yaw, *pitch);
    }
}

/// At the head of the HUD: build the world plane and re-project the cursor
/// (the `.hmod`'s `hud_into` hook; this fork draws its screens under
/// `hud`). Returns the mapped cursor, if the plane took it.
pub(super) fn hud_head(game: &mut crate::game::Game<'_>, size: [u32; 2]) {
    if !game.native_on(ID) {
        return;
    }
    let is_container = matches!(
        game.screen,
        crate::game::Screen::Inventory | crate::game::Screen::Creative
    ) && game.server_packs.prompt.is_none()
        && game.book.is_none();
    let gui = HudBatch::new(size, game.settings.gui_scale_inputs());
    let mapped = match runtime().lock() {
        Ok(mut rt) => rt.step_hud(is_container, gui.width, gui.height, game.cursor),
        Err(_) => None,
    };
    if let Some(mapped) = mapped {
        game.cursor = mapped;
    }
}

/// A container drag moved the cursor: through the plane, back to a GUI
/// point (the `.hmod`'s `inventory_drag_move` hook). The cursor is the
/// touch pointer on a phone: a finger's drag reaches this as a mouse's does.
pub(super) fn cursor_map(game: &mut crate::game::Game<'_>) {
    if !game.native_on(ID) {
        return;
    }
    let mapped = match runtime().lock() {
        Ok(mut rt) => rt.update_cursor(game.cursor.0, game.cursor.1),
        Err(_) => return,
    };
    game.cursor = mapped;
}

/// The screen's drawn vertices, put on the world plane (the `.hmod`'s hook
/// on the saving indicator's draw, which this fork draws right after the
/// open screen). With Remove backdrop, the full-screen dim behind the plane
/// is not drawn (the `.hmod`'s two backdrop hooks, here on the dim's own
/// vertices: unseen, and nothing else of the batch moves).
pub(super) fn hud_transform(batch: &mut HudBatch) {
    let (plane, gui_w, gui_h, subdivide, drop_shadow, remove_backdrop) = {
        let Ok(rt) = runtime().lock() else {
            return;
        };
        if !rt.is_active() {
            return;
        }
        let Some(plane) = rt.current_plane else {
            return;
        };
        (
            plane,
            plane.gui_w,
            plane.gui_h,
            rt.config.subdivide,
            rt.config.drop_shadow,
            rt.config.remove_backdrop,
        )
    };
    // The plane's face to the camera: with the camera behind it (a front
    // view, a swing not settled), the projection would draw the screen
    // mirrored and unworkable, so this frame keeps the flat screen.
    let facing = (plane.cam_pos[0] - plane.center[0]) * plane.normal[0] as f64
        + (plane.cam_pos[1] - plane.center[1]) * plane.normal[1] as f64
        + (plane.cam_pos[2] - plane.center[2]) * plane.normal[2] as f64;
    if facing <= 0.0 {
        return;
    }
    let start = (batch.blur_at as usize).min(batch.vertices.len());
    if start >= batch.vertices.len() {
        return;
    }
    if remove_backdrop {
        let mut i = start;
        while i + 6 <= batch.vertices.len() {
            let corners = [
                batch.vertices[i].pos,
                batch.vertices[i + 1].pos,
                batch.vertices[i + 2].pos,
                batch.vertices[i + 5].pos,
            ];
            if crate::game::spatial_transform::is_fullscreen_backdrop(corners, gui_w, gui_h) {
                for v in &mut batch.vertices[i..i + 6] {
                    v.color &= 0x00FF_FFFF;
                }
            }
            i += 1;
        }
    }

    let mut verts: Vec<crate::game::spatial_transform::GuiVert> = batch
        .vertices
        .iter()
        .map(|v| crate::game::spatial_transform::GuiVert {
            pos: v.pos,
            uv: v.uv,
            color: v.color,
            depth: v.depth,
            glint_uv: v.glint_uv,
            text: v.text,
        })
        .collect();

    let mut tags: Vec<(
        std::ops::Range<u32>,
        crate::game::spatial_transform::BlendTag,
    )> = batch
        .blends
        .iter()
        .map(|(range, blend)| {
            let tag = match blend {
                Blend::Depth(sc) => crate::game::spatial_transform::BlendTag::Depth(*sc),
                Blend::DepthGlint(sc) => crate::game::spatial_transform::BlendTag::DepthGlint(*sc),
                _ => crate::game::spatial_transform::BlendTag::Other,
            };
            (range.clone(), tag)
        })
        .collect();

    crate::game::spatial_transform::transform_screen_range(
        &mut verts,
        &mut tags,
        start,
        gui_w,
        gui_h,
        batch.scale,
        &plane,
        subdivide,
        drop_shadow,
    );

    batch.vertices = verts
        .into_iter()
        .map(|v| HudVertex {
            pos: v.pos,
            uv: v.uv,
            color: v.color,
            depth: v.depth,
            glint_uv: v.glint_uv,
            text: v.text,
        })
        .collect();

    for ((range, blend), (new_range, tag)) in batch.blends.iter_mut().zip(tags.into_iter()) {
        *range = new_range;
        match (blend, tag) {
            (Blend::Depth(sc), crate::game::spatial_transform::BlendTag::Depth(new_sc)) => {
                *sc = new_sc
            }
            (
                Blend::DepthGlint(sc),
                crate::game::spatial_transform::BlendTag::DepthGlint(new_sc),
            ) => *sc = new_sc,
            _ => {}
        }
    }
}

// ---- the mod's row and page -------------------------------------------------

pub(super) fn list(mods: &mut Vec<horizon_client::mod_api::NativeMod>) {
    let vi = vietnamese();
    let description = if vi {
        "Hiện màn hình hành trang và các bàn chế tạo thành một mặt phẳng 3D trong thế giới, \
         camera chuyển mượt qua vai người chơi. Con trỏ là ngón tay cảm ứng của bạn: chạm và \
         kéo trên mặt phẳng như trên màn hình thường. Mặc định tắt; bật ở trang này hoặc bằng \
         phím Spatial GUI (mặc định F8, gán được cho một nút cảm ứng)."
    } else {
        "Renders inventory and container screens as a 3D plane in the world with smooth \
         third-person over-the-shoulder camera transitions. The cursor is your touch pointer: \
         tap and drag on the plane as on the flat screen. Off by default; turn it on here or \
         with the Spatial GUI key (F8 by default, bindable to a touch button)."
    };
    let label = if vi {
        "Bật/tắt Spatial GUI"
    } else {
        "Toggle Spatial GUI"
    };
    mods.push(horizon_client::mod_api::NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: vec![[TOGGLE_KEY.into(), label.into(), TOGGLE_DEFAULT.into()]],
    });
}

/// One stepped setting of the page: its key, its English and Vietnamese
/// labels, its step and its range. A click takes the next step and wraps.
struct Step {
    key: &'static str,
    en: &'static str,
    vi: &'static str,
    step: f32,
    lo: f32,
    hi: f32,
    default: f32,
}

const STEPS: [Step; 12] = [
    Step {
        key: "camera_distance",
        en: "Camera distance",
        vi: "Khoảng cách camera",
        step: 0.25,
        lo: 0.5,
        hi: 6.0,
        default: 1.7,
    },
    Step {
        key: "camera_side_offset",
        en: "Camera side offset",
        vi: "Camera lệch ngang",
        step: 0.2,
        lo: -4.0,
        hi: 4.0,
        default: -1.2,
    },
    Step {
        key: "camera_height_offset",
        en: "Camera height offset",
        vi: "Camera lệch cao",
        step: 0.25,
        lo: -1.0,
        hi: 4.0,
        default: 1.5,
    },
    Step {
        key: "screen_distance",
        en: "Screen distance",
        vi: "Màn hình cách người",
        step: 0.25,
        lo: 0.5,
        hi: 8.0,
        default: 2.5,
    },
    Step {
        key: "screen_side_offset",
        en: "Screen side offset",
        vi: "Màn hình lệch ngang",
        step: 0.2,
        lo: -4.0,
        hi: 4.0,
        default: -0.6,
    },
    Step {
        key: "screen_height_offset",
        en: "Screen height offset",
        vi: "Màn hình lệch cao",
        step: 0.2,
        lo: -3.0,
        hi: 3.0,
        default: -0.4,
    },
    Step {
        key: "screen_yaw_offset",
        en: "Screen yaw offset",
        vi: "Màn hình xoay ngang",
        step: 10.0,
        lo: 0.0,
        hi: 360.0,
        default: 160.0,
    },
    Step {
        key: "screen_scale",
        en: "Screen scale",
        vi: "Cỡ màn hình",
        step: 0.25,
        lo: 0.5,
        hi: 8.0,
        default: 3.5,
    },
    Step {
        key: "transition_ms",
        en: "Transition time (ms)",
        vi: "Thời gian chuyển cảnh (ms)",
        step: 50.0,
        lo: 50.0,
        hi: 1500.0,
        default: 300.0,
    },
    Step {
        key: "fp_screen_distance",
        en: "First-person screen distance",
        vi: "Màn hình góc nhìn thứ nhất: khoảng cách",
        step: 0.25,
        lo: 0.5,
        hi: 5.0,
        default: 1.35,
    },
    Step {
        key: "fp_screen_scale",
        en: "First-person screen scale",
        vi: "Màn hình góc nhìn thứ nhất: cỡ",
        step: 0.25,
        lo: 0.5,
        hi: 6.0,
        default: 2.35,
    },
    Step {
        key: "fp_screen_yaw_offset",
        en: "First-person screen yaw offset",
        vi: "Màn hình góc nhìn thứ nhất: xoay ngang",
        step: 4.0,
        lo: 120.0,
        hi: 240.0,
        default: 172.0,
    },
];

/// The toggles before the steps: key, English label, Vietnamese label, default.
const TOGGLES: [(&str, &str, &str, bool); 5] = [
    (
        "mirror_third_person",
        "Mirror third person",
        "Soi gương góc nhìn thứ ba",
        false,
    ),
    (
        "remove_backdrop",
        "Remove backdrop",
        "Bỏ nền mờ phía sau",
        true,
    ),
    ("drop_shadow", "Drop shadow", "Bóng đổ của màn hình", true),
    ("subdivide", "Subdivide panels", "Chia nhỏ mặt phẳng", true),
    ("enabled", "Spatial GUI", "Spatial GUI", false),
];

pub(super) fn page(game: &crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let vi = vietnamese();
    let (on, off) = if vi {
        ("BẬT", "TẮT")
    } else {
        ("ON", "OFF")
    };
    // Enabled first (the list above keeps it last for its key's sake in clicks;
    // the page shows the switch at the top, as the `.hmod`'s page did).
    let enabled = flag(game, "enabled", false);
    buttons.push(format!("Spatial GUI: {}", if enabled { on } else { off }));
    let first = matches!(
        game.native_setting(ID, "view_mode").as_deref(),
        Some("first")
    );
    if vi {
        buttons.push(format!(
            "Chế độ xem: {}",
            if first { "thứ nhất" } else { "thứ ba" }
        ));
    } else {
        buttons.push(format!(
            "View mode: {}",
            if first {
                "first person"
            } else {
                "third person"
            }
        ));
    }
    for (key, en, vi_label, default) in TOGGLES.iter().filter(|(k, _, _, _)| *k != "enabled") {
        let label = if vi { vi_label } else { en };
        buttons.push(format!(
            "{label}: {}",
            if flag(game, key, *default) { on } else { off }
        ));
    }
    for s in &STEPS {
        let label = if vi { s.vi } else { s.en };
        let value = number(game, s.key, s.default, s.lo, s.hi);
        buttons.push(format!("{label}: {value:.2}"));
    }
}

pub(super) fn page_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    match button {
        0 => {
            let now = flag(game, "enabled", false);
            game.native_set_setting(ID, "enabled", if now { "false" } else { "true" });
        }
        1 => {
            let first = matches!(
                game.native_setting(ID, "view_mode").as_deref(),
                Some("first")
            );
            game.native_set_setting(ID, "view_mode", if first { "third" } else { "first" });
        }
        _ => {}
    }
    let toggles: Vec<&(&str, &str, &str, bool)> = TOGGLES
        .iter()
        .filter(|(k, _, _, _)| *k != "enabled")
        .collect();
    if (2..2 + toggles.len()).contains(&button) {
        let (key, _, _, default) = toggles[button - 2];
        let now = flag(game, key, *default);
        game.native_set_setting(ID, key, if now { "false" } else { "true" });
        return;
    }
    let at = button.wrapping_sub(2 + toggles.len());
    if let Some(s) = STEPS.get(at) {
        let now = number(game, s.key, s.default, s.lo, s.hi);
        let next = if now + s.step > s.hi {
            s.lo
        } else {
            now + s.step
        };
        game.native_set_setting(ID, s.key, &format!("{next:.2}"));
    }
}
