use crate::{cutscenes::{self as cs, Pose, Shot}, skills::{self as sk, EH_DROP, EH_LAND}};
pub fn cutscene(start: &sk::Start) -> cs::Cutscene {
    let power = start.power;
    let radius = sk::eh_radius(power);
    let above = |g: &dyn cs::Ground, mut p: cs::V, margin: f64| {
        if let Some(top) = g.top(p[0], p[2]) {
            p[1] = p[1].max(top + margin);
        }
        p
    };
    let mut shots: Vec<Shot> = Vec::new();
    // The hand on the remote.
    shots.push(Shot::cut(0, 9, |x, _, s| Pose {
        position: x.frame(x.feet, 1.35 - 0.15 * f64::from(s), 1.7 - 0.1 * f64::from(s), 2.1 - 0.25 * f64::from(s)),
        look: x.frame(x.feet, 0.36, 1.38, 0.62),
        fov: 40.0,
        roll: 0.0,
    }));
    // Over the shoulder, up at the sky where it will come from.
    shots.push(Shot::cut(9, 70, move |x, g, s| {
        let position = above(g, x.frame(x.feet, 1.2, 2.2, -3.5), 1.5);
        let target = x.target;
        let sky = [target[0], target[1] + 220.0, target[2]];
        let look = [
            target[0] + (sky[0] - target[0]) * f64::from(s),
            target[1] + 20.0 + 200.0 * f64::from(s),
            target[2] + (sky[2] - target[2]) * f64::from(s),
        ];
        Pose { position, look, fov: 62.0 - 8.0 * s, roll: 0.0 }
    }));
    // The fall, seen from the ground off to the side.
    shots.push(Shot::cut(70, 130, move |x, g, s| {
        let t = EH_DROP as f64 + f64::from(s) * f64::from(EH_LAND - EH_DROP);
        let hole = sk::eh_hole(x.target, power, t);
        let side = radius * 4.0 + 20.0;
        let position = above(g, x.frame(x.target, side, 3.0, -side * 0.6), 2.0);
        Pose { position, look: hole, fov: 70.0 - 10.0 * s, roll: 0.0 }
    }));
    // Feeding: a slow low orbit round it.
    shots.push(Shot::sweep(130, 230, 6, move |x, g, s| {
        let c = sk::eh_center(x.target, power);
        let a = (40.0 + 70.0 * f64::from(s)).to_radians();
        let d = radius * 3.6 + 10.0;
        let position = above(g, [c[0] + a.cos() * d, c[1] + radius * 0.5 + 3.0, c[2] + a.sin() * d], 2.0);
        Pose { position, look: c, fov: 64.0, roll: 3.0 * (1.0 - s) }
    }));
    // Pulled back and up: the whole sphere going.
    shots.push(Shot::sweep(230, 306, 14, move |x, g, s| {
        let c = sk::eh_center(x.target, power);
        let a = (110.0 + 40.0 * f64::from(s)).to_radians();
        let d = radius * (5.5 + 1.5 * f64::from(s)) + 20.0;
        let position = above(g, [c[0] + a.cos() * d, c[1] + radius * 1.6 + 8.0, c[2] + a.sin() * d], 3.0);
        Pose { position, look: c, fov: 60.0, roll: 0.0 }
    }));
    // In close as it shrinks, the lens drawing in.
    shots.push(Shot::cut(306, 346, move |x, g, s| {
        let c = sk::eh_center(x.target, power);
        let a = 160.0_f64.to_radians();
        let d = radius * (2.8 - 0.6 * f64::from(s)) + 6.0;
        let position = above(g, [c[0] + a.cos() * d, c[1] + radius * 0.25, c[2] + a.sin() * d], 2.0);
        Pose { position, look: c, fov: 55.0 - 20.0 * s, roll: 0.0 }
    }));
    // The flash, wide.
    shots.push(Shot::cut(346, 392, move |x, g, s| {
        let c = sk::eh_center(x.target, power);
        let a = 200.0_f64.to_radians();
        let d = radius * 9.0 + 40.0;
        let position = above(g, [c[0] + a.cos() * d, c[1] + radius * 2.0 + 15.0 + 10.0 * f64::from(s), c[2] + a.sin() * d], 4.0);
        Pose { position, look: c, fov: 72.0, roll: 0.0 }
    }));
    cs::Cutscene::from_shots(shots)
}
