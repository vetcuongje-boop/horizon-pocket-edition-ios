use super::*;

/// Helpers for native mods, kept as stable as the hook points.
// Native mods use these; nothing in Horizon does.
#[allow(dead_code)]
impl Game<'_> {
    pub(in crate::game) fn set_local_player_velocity(&mut self, velocity: [f64; 3]) -> bool {
        let Some(player) = self.player.as_mut() else { return false };
        if !velocity.iter().all(|v| v.is_finite() && v.abs() <= 10.0) {
            return false;
        }
        let [x, y, z] = velocity;
        player.velocity = horizon_core::geometry::Vec3::new(x, y, z);
        true
    }

    /// A snapshot of the current input preferences.
    pub(in crate::game) fn input_options(&self) -> ClientInputOptions {
        let settings = &self.settings;
        ClientInputOptions {
            sensitivity: settings.sensitivity,
            invert_x: settings.invert_x,
            invert_y: settings.invert_y,
            mouse_wheel_sensitivity: settings.mouse_wheel_sensitivity,
            discrete_scroll: settings.discrete_scroll,
            toggle_crouch: settings.toggle_crouch,
            toggle_sprint: settings.toggle_sprint,
            auto_jump: settings.auto_jump,
        }
    }
}
