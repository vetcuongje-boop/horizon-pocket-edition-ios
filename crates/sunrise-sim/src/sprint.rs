//! LocalPlayer sprint decisions around KeyboardInput.tick. Conditions are the
//! current player queries; setting sprint dispatches to the live attribute state.

/// The eight directions of the movement keys as (forward, left) steps, from straight ahead an
/// eighth of a turn to the left at a time: ahead, ahead and left, left, back and left, back,
/// back and right, right, ahead and right.
const EIGHT: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Keys {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub shift: bool,
    pub sprint: bool,
    /// A sampled stick or listener-edited move vector (`[left, forward]`),
    /// used instead of deriving the direction from the keys.
    pub analog: Option<[f32; 2]>,
}
impl Keys {
    pub fn direction(self) -> [f32; 2] {
        match self.analog {
            Some(v) => v,
            None => sunrise_game_data::move_input::keyboard_direction(
                self.forward,
                self.backward,
                self.left,
                self.right,
            ),
        }
    }
    /// Add a stick's move vector: past a third of its travel it presses the keys of the
    /// nearest of their eight directions, which the code reading keys sees (sprint, vehicles,
    /// the server's input packet, and a server's movement: `analog` cleared).
    pub fn with_stick(mut self, stick: Option<[f32; 2]>) -> Self {
        if let Some([left, forward]) = stick {
            if left.hypot(forward) > 0.3 {
                // 0 straight ahead, a quarter turn to the left.
                let eighth = (left.atan2(forward) / std::f32::consts::FRAC_PI_4).round() as i32;
                let (f, l) = EIGHT[eighth.rem_euclid(8) as usize];
                self.forward |= f > 0;
                self.backward |= f < 0;
                self.left |= l > 0;
                self.right |= l < 0;
            }
            self.analog = Some([left, forward]);
        }
        self
    }
    /// Starling: the movement keys and the stick's vector turned `eighths` eighths of a turn to
    /// the left: with the view turned as many eighths to the right (the Bridge button's,
    /// `pocket::BridgeView::turn`), they walk the way they did before it turned. Opposite keys
    /// cancel as `keyboard_direction` has them; the keys stay among their eight directions.
    pub fn turned(mut self, eighths: i32) -> Self {
        let f = i32::from(self.forward) - i32::from(self.backward);
        let l = i32::from(self.left) - i32::from(self.right);
        if let Some(at) = EIGHT.iter().position(|&d| d == (f, l)) {
            let (f, l) = EIGHT[(at as i32 + eighths).rem_euclid(8) as usize];
            self.forward = f > 0;
            self.backward = f < 0;
            self.left = l > 0;
            self.right = l < 0;
        }
        if let Some([left, forward]) = self.analog {
            let (sin, cos) = (eighths as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            self.analog = Some([left * cos + forward * sin, forward * cos - left * sin]);
        }
        self
    }
}

#[cfg(test)]
mod stick_tests {
    use super::{EIGHT, Keys};

    fn pressed(stick: [f32; 2]) -> (bool, bool, bool, bool) {
        let k = Keys::default().with_stick(Some(stick));
        (k.forward, k.backward, k.left, k.right)
    }

    #[test]
    fn a_stick_presses_the_keys_of_the_nearest_of_eight_directions() {
        // [left, forward]: a half-tilt diagonal is a diagonal, however far it is pushed.
        assert_eq!(pressed([0.0, 0.6]), (true, false, false, false));
        assert_eq!(pressed([-0.3, 0.34]), (true, false, false, true));
        assert_eq!(pressed([0.5, 0.1]), (false, false, true, false));
        assert_eq!(pressed([0.4, -0.45]), (false, true, true, false));
        assert_eq!(pressed([0.0, -1.0]), (false, true, false, false));
        // Within a third of its travel it presses nothing.
        assert_eq!(pressed([0.15, 0.2]), (false, false, false, false));
        // 20 degrees off ahead is still ahead; 25 degrees is the diagonal.
        let at = |deg: f32| [deg.to_radians().sin(), deg.to_radians().cos()];
        assert_eq!(pressed(at(20.0)), (true, false, false, false));
        assert_eq!(pressed(at(25.0)), (true, false, true, false));
    }

    /// Java's `Entity.getInputVector` on the ground: the keys' direction `[left, forward]` at a
    /// yaw (degrees), as the world's (x, z).
    fn world(dir: [f32; 2], yaw: f32) -> [f64; 2] {
        let (l, f) = (f64::from(dir[0]), f64::from(dir[1]));
        let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
        [l * cos - f * sin, f * cos + l * sin]
    }

    #[test]
    fn turned_keys_walk_the_way_they_did_before_the_view_turned() {
        // Back, turned an eighth to the left, is back and to the right; and round all eight.
        let back = Keys {
            backward: true,
            ..Keys::default()
        };
        let k = back.turned(1);
        assert_eq!(
            (k.forward, k.backward, k.left, k.right),
            (false, true, false, true)
        );
        let k = back.turned(-1);
        assert_eq!(
            (k.forward, k.backward, k.left, k.right),
            (false, true, true, false)
        );
        let k = back.turned(8);
        assert_eq!(
            (k.forward, k.backward, k.left, k.right),
            (false, true, false, false)
        );
        // Nothing pressed (or only opposite keys) stays as it is; jump and sneak are left alone.
        let none = Keys {
            forward: true,
            backward: true,
            jump: true,
            shift: true,
            ..Keys::default()
        }
        .turned(1);
        assert_eq!(
            (none.forward, none.backward, none.left, none.right),
            (true, true, false, false)
        );
        assert!(none.jump && none.shift);
        // Every direction, keys or stick, each way and with the view turned to match: the same
        // way across the world, at the same speed.
        for yaw in [0.0f32, 90.0, 180.0, 270.0, 37.0] {
            for turn in [-1, 1] {
                for (f, l) in EIGHT {
                    let keys = Keys {
                        forward: f > 0,
                        backward: f < 0,
                        left: l > 0,
                        right: l < 0,
                        ..Keys::default()
                    };
                    let before = world(keys.direction(), yaw);
                    let after = world(keys.turned(turn).direction(), yaw + 45.0 * turn as f32);
                    assert!(
                        (before[0] - after[0]).abs() < 1e-5 && (before[1] - after[1]).abs() < 1e-5,
                        "{yaw} {turn} {f} {l}: {before:?} {after:?}"
                    );
                    let stick = [0.31 * l as f32, 0.77 * f as f32 + 0.1];
                    let k = Keys::default().with_stick(Some(stick));
                    let before = world(k.direction(), yaw);
                    let after = world(k.turned(turn).direction(), yaw + 45.0 * turn as f32);
                    assert!(
                        (before[0] - after[0]).abs() < 1e-5 && (before[1] - after[1]).abs() < 1e-5,
                        "{yaw} {turn} {stick:?}: {before:?} {after:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_bridge_stick_walks_straight_along_the_bridge_at_the_diagonal_crouch_speed() {
        use sunrise_client_render::android_controls::pocket::BridgeView;
        // A crouched player at scale 1, in the middle of a block or off to a side, each way.
        for yaw in [0.0f32, 90.0, 180.0, 270.0, 200.0] {
            for from_middle in [[0.0, 0.0], [0.3, -0.3], [-0.45, 0.45], [0.6, -0.6]] {
                let bridge = BridgeView::facing(yaw, 0.3, 1.27, from_middle, 4.5);
                assert_ne!(bridge.turn, 0, "{yaw} {from_middle:?}");
                let face = [f64::from(bridge.face[0]), f64::from(bridge.face[2])];
                // The stick pulled straight back (and only just: a third of its travel), as the
                // tick has it while bridging: the keys turned, the stick's own vector dropped.
                for pull in [[0.0f32, -1.0], [0.12, -0.32], [-0.2, -0.9]] {
                    let mut keys = Keys::default().with_stick(Some(pull)).turned(bridge.turn);
                    keys.analog = None;
                    // Two keys at once: the game's diagonal crouch, 1.41 times one key's speed.
                    let crouched = sunrise_game_data::move_input::modify_input(
                        keys.direction(),
                        None,
                        Some(0.3),
                    );
                    let speed = f64::from(crouched[0].hypot(crouched[1]));
                    assert!(
                        (speed - 0.98 * 0.3 * std::f64::consts::SQRT_2).abs() < 1e-4,
                        "{yaw} {pull:?}: {speed}"
                    );
                    // Straight along the bridge, the way it grows.
                    let w = world(crouched, bridge.yaw);
                    let along = w[0] * face[0] + w[1] * face[1];
                    let across = w[0] * face[1] - w[1] * face[0];
                    assert!((along - speed).abs() < 1e-5, "{yaw} {pull:?}: {w:?}");
                    assert!(across.abs() < 1e-5, "{yaw} {pull:?}: {w:?}");
                }
                // Pushed ahead, back the way they came.
                let mut keys = Keys::default()
                    .with_stick(Some([0.0, 1.0]))
                    .turned(bridge.turn);
                keys.analog = None;
                let w = world(keys.direction(), bridge.yaw);
                let along = w[0] * face[0] + w[1] * face[1];
                assert!((along + 1.0).abs() < 1e-5, "{yaw}: {w:?}");
            }
        }
    }

    #[test]
    fn keys_move_the_eight_ways_at_full_speed_once_the_analog_vector_is_gone() {
        let mut k = Keys::default().with_stick(Some([-0.3, 0.34]));
        assert_eq!(k.direction(), [-0.3, 0.34]);
        k.analog = None;
        let [l, f] = k.direction();
        assert!(
            (l.hypot(f) - 1.0).abs() < 1e-4 && (l + f).abs() < 1e-4,
            "{l} {f}"
        );
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SprintState {
    pub trigger_time: i32,
    pub previous_forward: bool,
    pub previous_shift: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Conditions {
    pub sprinting: bool,
    pub mobility_restricted: bool,
    pub passenger: bool,
    pub vehicle_can_sprint: bool,
    pub vehicle_local: bool,
    pub enough_food: bool,
    pub may_fly: bool,
    pub flying: bool,
    pub shallow_water: bool,
    pub slow_item: bool,
    pub fall_flying: bool,
    pub under_water: bool,
    pub moving_slowly: bool,
    pub swimming: bool,
    pub in_water: bool,
    pub on_ground: bool,
    pub horizontal_collision: bool,
    pub minor_horizontal_collision: bool,
}
impl Conditions {
    fn possible(self, allow_shallow_water: bool, shallow_water: impl FnOnce(bool) -> bool) -> bool {
        !self.mobility_restricted
            && if self.passenger {
                self.vehicle_can_sprint && self.vehicle_local
            } else {
                self.enough_food || self.may_fly
            }
            && (allow_shallow_water || !shallow_water(self.shallow_water))
    }
    fn can_start(self, forward: bool, shallow_water: impl FnOnce(bool) -> bool) -> bool {
        !self.sprinting
            && forward
            && self.possible(self.flying, shallow_water)
            && !self.slow_item
            && (!self.fall_flying || self.under_water)
            && (!self.moving_slowly || self.under_water)
    }
    fn should_stop(
        self,
        forward: bool,
        shift: bool,
        shallow_water: impl FnOnce(bool) -> bool,
    ) -> bool {
        if self.swimming {
            !self.possible(true, shallow_water)
                || !self.in_water
                || (!forward && !self.on_ground && !shift)
        } else {
            !self.possible(self.flying, shallow_water)
                || !forward
                || (self.horizontal_collision && !self.minor_horizontal_collision)
        }
    }
}
impl SprintState {
    /// `LocalPlayer.aiStep`'s sprint phase.
    /// The default vanilla window is seven ticks; options can select 0..10.
    /// The setter runs for every native request, including repeated true requests.
    pub fn tick<E>(
        &mut self,
        keys: Keys,
        conditions: Conditions,
        window: i32,
        mut set_sprinting: impl FnMut(bool) -> Result<(), E>,
    ) -> Result<(), E> {
        self.tick_with_context(
            keys,
            conditions,
            window,
            &mut (),
            |_, vanilla| vanilla,
            |_, value| set_sprinting(value),
        )
    }

    /// Run each shallow-water query at its own `LocalPlayer.isSprintingPossible` check.
    /// A setter takes effect before a later query in the same tick.
    pub fn tick_with_context<C, E>(
        &mut self,
        keys: Keys,
        conditions: Conditions,
        window: i32,
        context: &mut C,
        mut shallow_water: impl FnMut(&C, bool) -> bool,
        mut set_sprinting: impl FnMut(&mut C, bool) -> Result<(), E>,
    ) -> Result<(), E> {
        if self.trigger_time > 0 {
            self.trigger_time -= 1;
        }
        let old_forward = self.previous_forward;
        let old_shift = self.previous_shift;
        let forward = keys.direction()[1] > 1.0e-5;
        self.previous_forward = forward;
        self.previous_shift = keys.shift;
        if old_shift || (conditions.slow_item && !conditions.passenger) || keys.backward {
            self.trigger_time = 0;
        }
        let mut sprinting = conditions.sprinting;
        if conditions.can_start(forward, |vanilla| shallow_water(context, vanilla)) {
            if !old_forward {
                if self.trigger_time > 0 {
                    set_sprinting(context, true)?;
                    sprinting = true;
                } else {
                    // `Options.sprintWindow` uses `IntRange(0, 10)`.
                    self.trigger_time = window.clamp(0, 10);
                }
            }
            if keys.sprint {
                set_sprinting(context, true)?;
                sprinting = true;
            }
        }
        if sprinting
            && conditions.should_stop(forward, keys.shift, |vanilla| {
                shallow_water(context, vanilla)
            })
        {
            set_sprinting(context, false)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing() -> Conditions {
        Conditions {
            enough_food: true,
            on_ground: true,
            ..Conditions::default()
        }
    }

    fn step(state: &mut SprintState, keys: Keys, sprinting: &mut bool) {
        let current = *sprinting;
        let mut next = current;
        state
            .tick(
                keys,
                Conditions {
                    sprinting: current,
                    ..standing()
                },
                7,
                |value| {
                    next = value;
                    Ok::<(), ()>(())
                },
            )
            .unwrap();
        *sprinting = next;
    }

    /// Vanilla sprint is a state. Releasing the sprint key, including on the
    /// jump tick, keeps it while forward is held; releasing forward stops it.
    #[test]
    fn sprint_survives_releasing_the_key_through_a_jump() {
        let mut state = SprintState::default();
        let mut sprinting = false;
        step(
            &mut state,
            Keys {
                forward: true,
                sprint: true,
                ..Keys::default()
            },
            &mut sprinting,
        );
        assert!(sprinting);
        step(
            &mut state,
            Keys {
                forward: true,
                jump: true,
                ..Keys::default()
            },
            &mut sprinting,
        );
        assert!(
            sprinting,
            "a jump after the sprint key comes up must stay a sprint"
        );
        step(
            &mut state,
            Keys {
                jump: true,
                ..Keys::default()
            },
            &mut sprinting,
        );
        assert!(!sprinting);
    }
}
