//! Revision-specific first-person pose adapter shared by the game binary and
//! `horizon-client` library through this engine crate. This layers authored action
//! deltas and a small procedural gait over Horizon poses, not Punchy's full renderer.
use glam::Mat4;
use std::cell::Cell;

/// Physical arm indices: right = 0 (`left == false`), left = 1 (`left == true`).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub authored: [Option<crate::attachments::StandardPose>; 2],
    pub enabled: bool,
    /// Gentle movement gait layered underneath authored action poses.
    pub locomotion: Mat4,
    /// Movement-specific poses per physical arm (swim, air and flight).
    pub movement_deltas: [Mat4; 2],
    pub deltas: [Mat4; 2],
    pub active: [bool; 2],
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            authored: [None, None],
            enabled: false,
            locomotion: Mat4::IDENTITY,
            movement_deltas: [Mat4::IDENTITY; 2],
            deltas: [Mat4::IDENTITY; 2],
            active: [false; 2],
        }
    }
}
thread_local! {
    static FRAME: Cell<Frame> = Cell::new(Frame::default());
}
/// Publish a complete frame at the beginning of first-person rendering.
/// Replacing the whole frame clears ownership left over from the previous one.
pub fn set_frame(frame: Frame) {
    FRAME.set(frame);
}
/// Apply the published view-space delta before the existing pose matrix.
pub fn transform(left: bool, value: Mat4) -> Mat4 {
    FRAME.with(|slot| {
        let frame = slot.get();
        let i = usize::from(left);
        if frame.enabled {
            let action = if frame.active[i] {
                frame.deltas[i]
            } else {
                Mat4::IDENTITY
            };
            frame.locomotion * frame.movement_deltas[i] * action * value
        } else {
            value
        }
    })
}
/// Apply procedural movement to an authored pose that already contains its action delta.
pub fn authored_transform(left: bool, value: Mat4) -> Mat4 {
    FRAME.with(|slot| {
        let frame = slot.get();
        if frame.enabled {
            frame.locomotion * frame.movement_deltas[usize::from(left)] * value
        } else {
            value
        }
    })
}
/// Whether the current clip owns this physical arm and replaces vanilla swing.
pub fn suppress_swing(left: bool) -> bool {
    FRAME.with(|slot| {
        let frame = slot.get();
        frame.enabled && frame.active[usize::from(left)]
    })
}

/// Authored source-skeleton poses, when the runtime opted into that renderer.
pub fn authored(left: bool) -> Option<crate::attachments::StandardPose> {
    FRAME.with(|slot| {
        let frame = slot.get();
        if frame.enabled {
            frame.authored[usize::from(left)]
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn disabled_adapter_preserves_pose_even_with_active_clip() {
        let pose = Mat4::from_rotation_y(0.4);
        set_frame(Frame {
            authored: [None, None],
            enabled: false,
            locomotion: Mat4::IDENTITY,
            movement_deltas: [Mat4::from_translation(Vec3::new(1.0, 1.0, 1.0)); 2],
            active: [true; 2],
            deltas: [Mat4::from_scale(Vec3::splat(2.0)); 2],
        });
        assert_eq!(transform(false, pose), pose);
        assert_eq!(transform(true, pose), pose);
        assert!(!suppress_swing(false));
        assert!(!suppress_swing(true));
    }
    #[test]
    fn locomotion_layers_under_idle_and_authored_arm_poses() {
        let gait = Mat4::from_translation(Vec3::new(0.01, -0.02, 0.0));
        let movement = Mat4::from_rotation_y(0.12);
        let action = Mat4::from_rotation_z(0.3);
        let base = Mat4::from_rotation_x(0.2);
        set_frame(Frame {
            authored: [None, None],
            enabled: true,
            locomotion: gait,
            movement_deltas: [movement, Mat4::IDENTITY],
            active: [true, false],
            deltas: [action, Mat4::IDENTITY],
        });
        assert_eq!(transform(false, base), gait * movement * action * base);
        assert_eq!(transform(true, base), gait * base);
        assert_eq!(authored_transform(false, action * base), gait * movement * action * base);
        set_frame(Frame::default());
    }

    #[test]
    fn physical_arm_ownership_is_independent_and_new_frame_clears_it() {
        let base = Mat4::from_rotation_z(0.3);
        let right = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let left = Mat4::from_rotation_x(0.7);
        set_frame(Frame {
            authored: [None, None],
            enabled: true,
            locomotion: Mat4::IDENTITY,
            movement_deltas: [Mat4::IDENTITY; 2],
            active: [true, false],
            deltas: [right, left],
        });
        assert_eq!(transform(false, base), right * base);
        assert_eq!(transform(true, base), base);
        assert!(suppress_swing(false));
        assert!(!suppress_swing(true));
        set_frame(Frame {
            authored: [None, None],
            enabled: true,
            locomotion: Mat4::IDENTITY,
            movement_deltas: [Mat4::IDENTITY; 2],
            active: [false, true],
            deltas: [right, left],
        });
        assert_eq!(transform(false, base), base);
        assert_eq!(transform(true, base), left * base);
        assert!(!suppress_swing(false));
        assert!(suppress_swing(true));
        set_frame(Frame::default());
        assert_eq!(transform(true, base), base);
        assert!(!suppress_swing(true));
    }
}
