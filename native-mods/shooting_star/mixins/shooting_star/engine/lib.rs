// Timeline and geometry from Oxyg1/shooting-star-horizon at 1b370ca (MIT).
pub mod skills;
pub mod cutscenes;
mod nova;
mod horizon;
use cutscenes::{Cutscene, Pose, Shot};
use skills::{Skill, Start};

pub fn film(skill: Skill, target: [f64; 3]) -> Cutscene {
    let power = skill.power().initial;
    let start = Start { skill, mine: true, origin: target, target, yaw: 0., seed: 0, power, speed: 1. };
    match skill {
        Skill::ShootingStar => cutscenes::star(f64::from(power)),
        Skill::Gungnir => cutscenes::gungnir(power),
        Skill::SevenStars => cutscenes::seven(power, std::array::from_fn(|i| {
            let [x,z] = skills::dipper_node(i, 0., 0.04);
            [target[0]+x, target[1], target[2]+z]
        })),
        Skill::Supernova => nova::cutscene(&start),
        Skill::EventHorizon => horizon::cutscene(&start),
        Skill::Gravitia | Skill::Tesseract => {
            let radius = if skill == Skill::Gravitia { 18. } else { 10. };
            Cutscene::from_shots(vec![Shot::cut(0, skill.impact(), move |subject, _, t| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(t)).sin_cos();
                Pose { position: subject.frame(subject.target, radius*sin, 4. + 10.*f64::from(t), radius*cos),
                    look: subject.target, fov: 65., roll: 0. }
            })])
        }
    }
}

/// Trace only on cast. Stay inside the terrain visible to the cinematic camera.
pub fn target(skill: Skill, ground: &dyn cutscenes::Ground, eye: [f64;3], yaw: f32, pitch: f32) -> [f64;3] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let (down, flat) = f64::from(pitch).to_radians().sin_cos();
    let dir = [-sin * flat, -down, cos * flat];
    let reach = skill.reach().min(ground.reach());
    for step in 1..=(reach * 4.) as usize {
        let pos = std::array::from_fn(|i| eye[i] + dir[i] * step as f64 * 0.25);
        if ground.solid(pos) { return pos; }
    }
    let ahead = skill.sky_aim().min(reach);
    let x = eye[0] - sin * ahead;
    let z = eye[2] + cos * ahead;
    [x, ground.top(x, z).unwrap_or(eye[1]), z]
}

#[cfg(test)]
mod aiming {
    use super::*;
    struct Wall(f64);
    impl cutscenes::Ground for Wall {
        fn solid(&self, pos: [f64; 3]) -> bool { pos[2] >= self.0 }
        fn top(&self, _: f64, _: f64) -> Option<f64> { Some(70.) }
        fn reach(&self) -> f64 { 48. }
    }
    #[test]
    fn hits_wall_or_aims_at_ground_within_view() {
        let cast = |wall, pitch| target(Skill::SevenStars, &Wall(wall), [0.,64.,0.], 0., pitch);
        assert_eq!(cast(7., 0.), [0.,64.,7.]);
        assert_eq!(cast(60., -45.), [0.,70.,48.]);
    }
}

/// Mobile blast budget: one vanilla explosion per impact, never a frame loop.
pub fn impact(skill: Skill, tick: i32, [x,y,z]: [f64;3]) -> Option<([f64;3], f32)> {
    if skill == Skill::SevenStars {
        let i = (0..7).find(|&i| skills::dipper_land_tick(i) == tick)?;
        let [dx,dz] = skills::dipper_node(i, 0., 0.04);
        return Some(([x + dx,y,z + dz], 2.5));
    }
    let when = if skill == Skill::Supernova { skills::SN_HIT } else { skill.impact() };
    let radius = match skill {
        Skill::Gungnir => 3.,
        Skill::EventHorizon | Skill::Supernova => 5.,
        _ => 4.,
    };
    (tick == when).then_some(([x,y,z], radius))
}

#[test]
fn impacts_are_bounded_and_on_time() {
    for skill in Skill::ALL {
        let hits: Vec<_> = (0..skill.duration()).filter(|&t| impact(skill,t,[0.;3]).is_some()).collect();
        if skill == Skill::SevenStars { assert_eq!(hits, [290,306,322,338,354,370,386]); }
        else if skill == Skill::Supernova { assert_eq!(hits, [skills::SN_HIT]); }
        else { assert_eq!(hits, [skill.impact()]); }
    }
}
