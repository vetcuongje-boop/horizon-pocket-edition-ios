// Invert the pitch (Y) mouse axis when the Gyro setting is on: $value is
// the `yo` parameter of Game::turn_player at one of its three reads.
fn gyro_invert_pitch(value: f64) -> f64 {
    if crate::game::gyro::invert_y() {
        -value
    } else {
        value
    }
}
