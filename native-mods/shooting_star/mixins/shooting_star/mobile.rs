// iOS adaptation of Oxyg1/shooting-star-horizon 1b370ca, MIT.
// Use the game's existing line buffer rather than desktop Java/GLSL post-processing.
use std::cell::Cell;
use std::time::Instant;
use horizon_client::world_geometry::WorldGeometry;
use mod_api::{WorldDepth, WorldLine};
use starling_stellar::{skills::{self, Skill}, cutscenes::{self, Subject, Cutscene}};
use std::cell::RefCell;

thread_local! {
    static MODE: Cell<u8> = const { Cell::new(0) };
    static FILM: RefCell<Option<(Cutscene, Subject)>> = const { RefCell::new(None) };
    static CASTS: Cell<[Option<Instant>; skills::SKILLS]> = const { Cell::new([None; skills::SKILLS]) };
    static NEXT: Cell<Option<Skill>> = const { Cell::new(None) };
    static ACTIVE: Cell<Option<(Skill, i32, [f64; 3], u8)>> = const { Cell::new(None) };
}

const OPTIONS: [(&str, &str, f32, f32, f32, f32); 3] = [
    ("camera_weight", "Cinematic camera (%)", 0., 100., 5., 100.),
    ("blast_scale", "Impact radius (%)", 10., 100., 5., 100.),
    ("line_width", "Effect line width", 1., 5., 0.5, 2.),
];
fn option(game: &super::Game<'_>, i: usize) -> f32 {
    let (key, _, lo, hi, _, default) = OPTIONS[i];
    game.native_setting("shooting_star", key).and_then(|s| s.parse::<f32>().ok())
        .filter(|n| n.is_finite()).unwrap_or(default).clamp(lo, hi)
}
thread_local! {
    static STYLE: Cell<[f32;3]> = const { Cell::new([100.,100.,2.]) };
}
pub(super) fn buttons(game: &super::Game<'_>, out: &mut Vec<String>) {
    out.extend(Skill::ALL.map(|s| match remaining(s) {
        0 => s.title().to_owned(),
        secs => format!("{} ({secs}s)", s.title()),
    }));
    out.push(["Impact: visuals only", "Impact: damage", "Impact: damage + break blocks"][MODE.get() as usize].into());
    out.push("Cancel skill and pending impacts".into());
    for (i, (key,label,lo,hi,step,_)) in OPTIONS.into_iter().enumerate() {
        let value = option(game, i);
        out.push(format!("{key}\x1f{lo}\x1f{hi}\x1f{step}\x1f{label}: {value}"));
    }
}

fn remaining(skill: Skill) -> u64 {
    let Some(at) = CASTS.get()[skill.index() as usize] else { return 0 };
    skill.cooldown().div_ceil(20).saturating_sub(at.elapsed().as_secs())
}

pub(super) fn queue(index: usize) {
    if index == skills::SKILLS + 1 {
        NEXT.set(None);
        FILM.replace(None);
        ACTIVE.set(None);
    } else if index == skills::SKILLS {
        MODE.set((MODE.get() + 1) % 3);
        NEXT.set(None);
    } else {
        NEXT.set(Skill::ALL.get(index).copied());
    }
}

pub(super) fn draw(game: &super::Game<'_>, draw: &mut WorldGeometry) {
    if !game.native_on("shooting_star") {
        NEXT.set(None);
        FILM.replace(None);
        ACTIVE.set(None);
        return;
    }
    if game.native_playing() && NEXT.get().is_some()
        && let Some(cam) = game.native_camera()
        && let Some(skill) = NEXT.take()
        && remaining(skill) == 0
    {
        let (s, c) = f64::from(cam.yaw).to_radians().sin_cos();
        let feet = cam.position;
        let target = starling_stellar::target(skill, &Terrain(game), feet, cam.yaw, cam.pitch);
        let mut casts = CASTS.get();
        casts[skill.index() as usize] = Some(Instant::now());
        CASTS.set(casts);
        STYLE.set(std::array::from_fn(|i| option(game, i)));
        let subject = Subject { feet, target, forward: [-s, 0., c] };
        FILM.replace(Some((starling_stellar::film(skill, target), subject)));
        ACTIVE.set(Some((skill, 0, target, MODE.get())));
    }
    let Some((skill, age, [x,y,z], _)) = ACTIVE.get() else { return };
    let ticks = f64::from(age) + game.frame_world_partial_tick().clamp(0., 1.);
    let t = ticks / f64::from(skill.duration());
    if t >= 1.0 {
        FILM.replace(None);
        ACTIVE.set(None);
        return;
    }
    let color = skill.color() | (((1.0 - t) * 255.) as u32) << 24;
    let width = STYLE.get()[2];
    let mut line = |a, b| {
        let _ = draw.lines(&[WorldLine::new(a, b, color, width, WorldDepth::Tested)]);
    };
    if skill == Skill::SevenStars {

        let star = |i: usize| {
            let [a,b] = skills::dipper_node(i, 0., 0.04);
            [x + a, y, z + b]
        };
        for i in 0..7 {
            let age = ticks - f64::from(skills::dipper_land_tick(i));
            if age < -32. { continue; }
            let [sx, _, sz] = star(i);
            let h = (-age).max(0.) * 2.;
            line([sx,y+h,sz], [sx,y+h+5.,sz]);
        }
        for (k, [a,b]) in skills::DIPPER_LINKS.into_iter().enumerate() {
            let progress = ((ticks - f64::from(skills::dipper_link_tick(k))) / 5.).clamp(0.,1.);
            if progress == 0. { break; }
            let (from, to) = (star(a), star(b));
            line(from, std::array::from_fn(|i| from[i] + progress * (to[i] - from[i])));
        }
        return;
    }
    // The four concentric waves are visual, not 64 additional explosions.
    if skill == Skill::Tesseract && ticks >= f64::from(skills::tess_wave_tick(0)) {
        for i in 0..8 {
            for j in 0..8 {
                let since = ticks - f64::from(skills::tess_wave_tick(skills::tess_ring(i,j)));
                if since < 0. { continue; }
                let lift = f64::from(skills::tess_lift(0, i, j, 1.)) * 0.04;
                let h = lift * (since / 24.).clamp(0., 1.);
                let a = x + (f64::from(i) - 3.5) * 1.5;
                let b = z + (f64::from(j) - 3.5) * 1.5;
                line([a,y+h,b], [a,y+h+1.,b]);
            }
        }
        return;
    }
    let radius = match skill {
        Skill::EventHorizon => 7. * (1. - t),
        Skill::Supernova => skills::sn_ring(ticks, skill.power().initial) * 0.04,
        Skill::Gungnir => skills::gungnir_front(ticks, 10.),
        Skill::ShootingStar => skills::beam_radius(ticks, 3.),
        _ => 3. + (t * 10.).sin(),
    };
    if radius <= 0. { return; }
    let segments = if skill == Skill::Tesseract { 4 } else { 48 };
    let point = |i| {
        let angle = std::f64::consts::TAU * (i as f64 / segments as f64 + t);
        let (s,c) = angle.sin_cos();
        let rise = if skill == Skill::Gravitia { s * radius } else { 0. };
        [x + c * radius, y + rise, z + s * radius]
    };
    for i in 0..segments { line(point(i), point(i+1)); }
    if matches!(skill, Skill::ShootingStar | Skill::Gungnir) {
        line([x, y + 64., z], [x, y - 6., z]);
    }
}

struct Terrain<'a, 'b>(&'a super::Game<'b>);
impl cutscenes::Ground for Terrain<'_, '_> {
    fn top(&self, x: f64, z: f64) -> Option<f64> {
        Some(f64::from(self.0.rain_height(x.floor() as i32, z.floor() as i32)))
    }
    fn solid(&self, pos: [f64; 3]) -> bool {
        let [x,y,z] = pos.map(|v| v.floor() as i32);
        self.0.world.block(x, y, z).0 != 0
    }
}

pub(super) fn pose(game: &super::Game<'_>, pos: &mut [f64;3], yaw: &mut f32, pitch: &mut f32) {
    let Some((_, age, _, _)) = ACTIVE.get() else { return };
    if !game.native_on("shooting_star") || !game.native_playing() { return; }
    FILM.with_borrow(|film| {
        let Some((film, subject)) = film else { return };
        let t = age as f32 + game.frame_world_partial_tick().clamp(0., 1.) as f32;
        if film.finished(t) { return; }
        if let Some(shot) = film.pose(t, subject, &Terrain(game)) {
            let view = cutscenes::blend(*pos, *yaw, *pitch, &shot, film.weight(t, None) * STYLE.get()[0] / 100.);
            *pos = view.position;
            *yaw = view.yaw();
            *pitch = view.pitch();
        }
    });
}

pub(super) fn tick(game: &mut super::Game<'_>) {
    let Some((skill, age, at, mode)) = ACTIVE.get() else { return };
    if !game.native_on("shooting_star") || age >= skill.duration() {
        ACTIVE.set(None);
        FILM.replace(None);
        return;
    }
    ACTIVE.set(Some((skill, age + 1, at, mode)));
    // Never simulate authoritative damage on remote worlds or shared servers.
    if mode == 0 || game.remote.is_some() || game.lan.is_some() { return; }
    let Some((center, power)) = starling_stellar::impact(skill, age + 1, at) else { return };
    use super::explosion::BlockInteraction;
    let blocks = if mode == 2 { BlockInteraction::DestroyWithDecay } else { BlockInteraction::Keep };
    if let Err(err) = game.server_explode(center, power * STYLE.get()[1] / 100., blocks, false) {
        log::warn!("Shooting Star impact: {err}");
    }
}

pub(super) fn clear() {
    MODE.set(0);
    CASTS.set([None; skills::SKILLS]);
    NEXT.set(None);
    ACTIVE.set(None);
    FILM.replace(None);
}
