// Actions & Stuff PE: the extra pose of the first-person hands, which the game works out each frame
// (`crate::game::actions_stuff_glue`) and the hands' view space takes on here (`HandSway::to_world`).
// Translation in blocks (+x right, +y up, -z into the screen), then yaw, pitch and roll in
// degrees.
use std::sync::Mutex;

static POSE: Mutex<Option<[f32; 6]>> = Mutex::new(None);

/// The pose from now on; None leaves the hands as the game draws them.
pub fn set(pose: Option<[f32; 6]>) {
    *POSE.lock().unwrap_or_else(|e| e.into_inner()) = pose;
}

/// The hands' view space to world space with the pose put on.
pub fn apply(to_world: glam::Mat4) -> glam::Mat4 {
    let Some([x, y, z, pitch, yaw, roll]) = *POSE.lock().unwrap_or_else(|e| e.into_inner()) else {
        return to_world;
    };
    to_world
        * glam::Mat4::from_translation(glam::Vec3::new(x, y, z))
        * glam::Mat4::from_rotation_y(yaw.to_radians())
        * glam::Mat4::from_rotation_x(pitch.to_radians())
        * glam::Mat4::from_rotation_z(roll.to_radians())
}
