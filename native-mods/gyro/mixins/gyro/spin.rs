// RETURN on Game::spinning_matrix: lean the whole rendered world around
// the screen centre by the current bank. Every model tilts with it.
fn gyro_spin(value: glam::Mat4) -> glam::Mat4 {
    let roll = crate::game::gyro::get_roll();
    if roll.abs() > 0.001 {
        value * glam::Mat4::from_rotation_z(roll.to_radians())
    } else {
        value
    }
}
