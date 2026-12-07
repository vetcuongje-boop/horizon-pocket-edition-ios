// Horizon PE (0.20.11): a mob of the world drawn on the CPU (`render_with_hidden`: a player, a
// mob in armour, a modded or glowing one) that has just died: as `mob_skinned`, with its armour.
fn horizon_physics_mob_hidden(
    m: &Mob,
    alpha: f32,
    camera: glam::DVec3,
    atlas: Atlas,
    light: u32,
    data: &MobData,
    extra: &[(&Part, [f32; 4], u32, u32, bool)],
    out: &mut Vec<Vertex>,
) -> ::core::ops::ControlFlow<()> {
    use crate::native_horizon_physics as hp;
    if m.alive() || !hp::deaths_on() {
        return ::core::ops::ControlFlow::Continue(());
    }
    if hp::RENDER.enter() {
        return ::core::ops::ControlFlow::Continue(());
    }
    if hp::first_death(m.id) {
        let start = out.len();
        hp::capture_begin();
        // The CPU drawing, whose parts the capture marks (`draw_normals`); its own hooks see
        // the guard and draw.
        render_with(m, alpha, camera, atlas, light, data, extra, out);
        let marks = hp::capture_end();
        let velocity = [
            (m.position.x - m.previous.x) * 20.0,
            (m.position.y - m.previous.y) * 20.0,
            (m.position.z - m.previous.z) * 20.0,
        ];
        hp::spawn_mob(&out[start..], &marks, start, [camera.x, camera.y, camera.z], velocity);
        out.truncate(start);
    }
    hp::RENDER.leave();
    ::core::ops::ControlFlow::Break(())
}
