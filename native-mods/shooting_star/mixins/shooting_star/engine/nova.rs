use crate::{cutscenes::{self as cs, Pose, Shot}, skills as sk};
pub fn cutscene(start: &sk::Start) -> cs::Cutscene {
    let power = start.power;
    let radius = sk::sn_radius(power);
    let above = |g: &dyn cs::Ground, mut p: cs::V, margin: f64| {
        if let Some(top) = g.top(p[0], p[2]) {
            p[1] = p[1].max(top + margin);
        }
        p
    };
    let mut shots: Vec<Shot> = Vec::new();
    shots.push(Shot::cut(0, 9, |x, _, s| Pose {
        position: x.frame(x.feet, 1.35 - 0.15 * f64::from(s), 1.7 - 0.1 * f64::from(s), 2.1 - 0.25 * f64::from(s)),
        look: x.frame(x.feet, 0.36, 1.38, 0.62),
        fov: 40.0,
        roll: 0.0,
    }));
    // Up at the sky where it is lit.
    shots.push(Shot::cut(9, 64, move |x, g, s| {
        let position = above(g, x.frame(x.feet, 1.0, 1.8, -2.5), 1.5);
        let star = sk::sn_star(x.target);
        Pose { position, look: star, fov: 58.0 - 10.0 * s, roll: 0.0 }
    }));
    // The swell, from out on the land: the giant over the hills.
    shots.push(Shot::sweep(64, 150, 8, move |x, g, s| {
        let a = (200.0 + 25.0 * f64::from(s)).to_radians();
        let d = radius * 1.4 + 60.0;
        let t = x.target;
        let position = above(g, [t[0] + a.cos() * d, t[1] + 4.0, t[2] + a.sin() * d], 2.0);
        Pose { position, look: sk::sn_star(t), fov: 62.0 - 8.0 * s, roll: 0.0 }
    }));
    // In close on its boiling face.
    shots.push(Shot::cut(150, 222, move |x, g, s| {
        let a = 225.0_f64.to_radians();
        let d = radius * 1.4 + 60.0;
        let t = x.target;
        let position = above(g, [t[0] + a.cos() * d, t[1] + 4.0, t[2] + a.sin() * d], 2.0);
        Pose { position, look: sk::sn_star(t), fov: 22.0 - 8.0 * s, roll: 0.0 }
    }));
    // It falls in: the lens snaps out.
    shots.push(Shot::cut(222, 252, move |x, g, s| {
        let a = 225.0_f64.to_radians();
        let d = radius * 1.4 + 60.0;
        let t = x.target;
        let position = above(g, [t[0] + a.cos() * d, t[1] + 4.0, t[2] + a.sin() * d], 2.0);
        Pose { position, look: sk::sn_star(t), fov: 14.0 + 56.0 * s * s, roll: 0.0 }
    }));
    // The front coming for the camera, low on the land.
    shots.push(Shot::cut(252, 330, move |x, g, s| {
        let a = 120.0_f64.to_radians();
        let d = radius * 0.85;
        let t = x.target;
        let position = above(g, [t[0] + a.cos() * d, t[1] + 2.0, t[2] + a.sin() * d], 1.6);
        let look = [t[0], t[1] + 18.0 + 20.0 * f64::from(s), t[2]];
        Pose { position, look, fov: 74.0, roll: 2.0 * s }
    }));
    // Up over the burnt land under a sky made day.
    shots.push(Shot::sweep(330, 410, 12, move |x, g, s| {
        let a = (120.0 + 30.0 * f64::from(s)).to_radians();
        let d = radius * (0.85 + 0.6 * f64::from(s));
        let t = x.target;
        let position = above(g, [t[0] + a.cos() * d, t[1] + 6.0 + radius * 0.9 * f64::from(s), t[2] + a.sin() * d], 3.0);
        Pose { position, look: [t[0], t[1] + 40.0 * f64::from(s), t[2]], fov: 70.0, roll: 0.0 }
    }));
    cs::Cutscene::from_shots(shots)
}
