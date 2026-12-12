// own half: settings (one per animation, the
// sliders and the enum choices of config screen), translated
// into every language the mod ships. No game types here; `glue.rs`
// applies it. This file is also the bundle's Cargo library, so its tests run
// without a Horizon build.

pub const ID: &str = "bodymotion";
pub const NAME: &str = "Body Motion";
pub const VERSION: &str = "0.3.2";
pub const DESCRIPTION: &str = "Smoother and more expressive third-person animations: eating, drinking, climbing, riding, maps, lanterns and more.";

const KEY_ON: &str = "bodymotion.master";
const KEY_EAT: &str = "bodymotion.consume";
const KEY_LADDER: &str = "bodymotion.climb";
const KEY_ROTATE_LADDER: &str = "bodymotion.align_ladder";
const KEY_LADDER_AMP: &str = "bodymotion.climb_swing";
const KEY_LADDER_HEIGHT: &str = "bodymotion.climb_reach";
const KEY_LADDER_SPEED: &str = "bodymotion.climb_pace";
const KEY_BOAT: &str = "bodymotion.row";
const KEY_SWAP: &str = "bodymotion.handoff";
const KEY_BURN: &str = "bodymotion.alight";
const KEY_FREEZE: &str = "bodymotion.shiver";
const KEY_CRAWL: &str = "bodymotion.belly";
const KEY_SLEEP: &str = "bodymotion.rest";
const KEY_MAPS: &str = "bodymotion.map3d";
const KEY_BOW_FIXES: &str = "bodymotion.bow_offhand";
const KEY_HOLDING: &str = "bodymotion.hold_list";
const KEY_LANTERNS: &str = "bodymotion.lamp_list";
const KEY_ANIMATE_LANTERNS: &str = "bodymotion.sway_lamps";
const KEY_HUG: &str = "bodymotion.embrace";
const KEY_PET: &str = "bodymotion.stroke";
const KEY_NARUTO: &str = "bodymotion.dash";
const KEY_FALLING: &str = "bodymotion.tumble";
const KEY_HORSE: &str = "bodymotion.ride_horse";
const KEY_HORSE_LEG: &str = "bodymotion.horse_stance";
const KEY_ROTATION: &str = "bodymotion.body_lock";
const KEY_ROTATION_MODE: &str = "bodymotion.body_lock_mode";
const KEY_LIMIT_FP: &str = "bodymotion.lock_first_person";
const KEY_ROTATION_EVERYONE: &str = "bodymotion.lock_remote";
const KEY_MAX_NORMAL: &str = "bodymotion.head_limit";
const KEY_MAX_BLOCKING: &str = "bodymotion.block_head_limit";
const KEY_CLAMP: &str = "bodymotion.bow_clamp";
const KEY_ELYTRA: &str = "bodymotion.glide_tweak";
const KEY_SMOOTHING: &str = "bodymotion.smooth";
const KEY_DISABLE_LEG_SMOOTHING: &str = "bodymotion.smooth_legs";
const KEY_SMOOTHING_SPEED: &str = "bodymotion.smooth_speed";
const KEY_HOLD_MODE: &str = "bodymotion.hold_mode";
const KEY_HOLD_TARGET: &str = "bodymotion.hold_target";
const KEY_HOLD_ITEM_OFFSET: &str = "bodymotion.hold_offset_item";
const KEY_HOLD_CAMERA_OFFSET: &str = "bodymotion.hold_offset_camera";
const KEY_HOLD_ONLY_SELF: &str = "bodymotion.hold_self_only";
const KEY_DONT_HOLD_BED: &str = "bodymotion.bed_hands";

/// Tab identifiers used by the item lists: 0 = Settings, 1 = Hold Up Items,
/// 2 = Lanterns (the screen's tab order).
pub(crate) const ITEM_TAB_HOLDING: usize = 1;

/// Default holding-items list (stored under `holdingItems`).
pub const DEFAULT_HOLDING: &[&str] = &[
    "minecraft:clock",
    "minecraft:compass",
    "minecraft:recovery_compass",
    "minecraft:torch",
    "minecraft:soul_torch",
    "minecraft:lantern",
    "minecraft:soul_lantern",
];

/// Default lantern-items list (stored under `lanternItems`).
pub const DEFAULT_LANTERNS: &[&str] = &[
    "minecraft:lantern",
    "minecraft:soul_lantern",
    "minecraft:copper_lantern",
    "minecraft:oxidized_copper_lantern",
    "minecraft:weathered_copper_lantern",
    "minecraft:exposed_copper_lantern",
    "minecraft:waxed_copper_lantern",
    "minecraft:waxed_oxidized_copper_lantern",
    "minecraft:waxed_weathered_copper_lantern",
    "minecraft:waxed_exposed_copper_lantern",
];

/// `RotationLock` (enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationLock {
    None,
    Fixed,
    Smooth,
}

/// `HoldUpModes` (enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldUpMode {
    Config,
    All,
    None,
    ConfigInverted,
}

/// `HoldUpTarget` (enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldUpTarget {
    None,
    Camera,
}

/// One row of the Settings tab, in order. Headings and the
/// disabled rows carry an index into their own label tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Heading(usize),
    Toggle(usize),
    Slider(usize),
    Choice(usize),
    Disabled(usize),
    Blank,
}

pub const ROW_COUNT: usize = 51;

const ROWS: [Row; ROW_COUNT] = [
    Row::Heading(0),
    Row::Toggle(0),
    Row::Toggle(1),
    Row::Toggle(2),
    Row::Slider(0),
    Row::Slider(1),
    Row::Slider(2),
    Row::Toggle(3),
    Row::Toggle(4),
    Row::Toggle(5),
    Row::Toggle(6),
    Row::Toggle(26),
    Row::Toggle(7),
    Row::Toggle(8),
    Row::Toggle(9),
    Row::Toggle(10),
    Row::Toggle(11),
    Row::Blank,
    Row::Heading(1),
    Row::Toggle(12),
    Row::Toggle(13),
    Row::Slider(3),
    Row::Blank,
    Row::Heading(2),
    Row::Choice(0),
    Row::Toggle(14),
    Row::Toggle(15),
    Row::Toggle(16),
    Row::Blank,
    Row::Heading(3),
    Row::Slider(4),
    Row::Slider(5),
    Row::Blank,
    Row::Heading(4),
    Row::Choice(1),
    Row::Toggle(17),
    Row::Slider(6),
    Row::Choice(2),
    Row::Slider(7),
    Row::Toggle(18),
    Row::Blank,
    Row::Heading(5),
    Row::Toggle(19),
    Row::Toggle(20),
    Row::Toggle(21),
    Row::Toggle(22),
    Row::Blank,
    Row::Heading(6),
    Row::Toggle(23),
    Row::Toggle(24),
    Row::Toggle(25),
];

pub fn row(i: usize) -> Row {
    ROWS.get(i).copied().unwrap_or(Row::Blank)
}

/// The number of toggle settings (the same order as `get`/`click`).
pub const TOGGLE_COUNT: usize = 27;
/// The number of slider settings (the same order as `slider`).
pub const SLIDER_COUNT: usize = 8;
/// The number of enum choices (the same order as `choice`).
pub const CHOICE_COUNT: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Master switch: `false` turns every animation off.
    pub enabled: bool,
    pub eat_drink: bool,
    pub ladder: bool,
    /// The body snaps to face the ladder while climbing.
    pub rotate_to_ladder: bool,
    pub ladder_amplifier: f32,
    pub ladder_arm_height: f32,
    pub ladder_arm_speed: f32,
    pub boat: bool,
    pub item_swap: bool,
    pub burning: bool,
    pub freezing: bool,
    pub crawling: bool,
    /// Arms lie still in bed (`freezeArmsInBed`).
    pub sleep: bool,
    /// In-world map rendering: the held map is drawn as a 3D map.
    pub maps: bool,
    /// Bow animation fixes: the other hand's item hides while a bow or
    /// crossbow is drawn or charged.
    pub offhand_hiding: bool,
    /// Items that are "held up" (the Hold Up Items tab).
    pub holding_items: Vec<String>,
    /// Items that are animated lanterns (the Lanterns tab).
    pub lantern_items: Vec<String>,
    /// Whether lantern animations are active.
    pub animate_lanterns: bool,
    /// Simple hugging animation (`huggingAnimation`).
    pub hug: bool,
    /// Petting wolves and cats (`petAnimation`).
    pub pet: bool,
    /// Arms back while sprinting (`narutoRunning`).
    pub naruto: bool,
    /// Arms flail while falling (`fallingAnimation`).
    pub falling: bool,
    /// Horse riding arm pose (`enableHorseAnimation`).
    pub horse: bool,
    /// Horse riding leg pose (`enableHorseLegAnimation`); the screen shows it
    /// greyed out, as the port does not pose the legs separately.
    pub horse_leg: bool,
    /// The body turns to the head while eating/drinking/blocking
    /// (`enableRotationLocking`).
    pub rotation_lock: bool,
    /// `RotationLock`: None/Fixed/Smooth.
    pub rotation_mode: RotationLock,
    /// Only lock the rotation in first person.
    pub limit_rotation_fp: bool,
    /// Apply the rotation lock to every player, not just the camera entity.
    pub rotation_everyone: bool,
    /// Crossbow poses clamp their arm angles (`clampCrossbowAnimations`).
    pub clamp_crossbow: bool,
    /// Elytra limbs react to speed (`tweakElytraAnimation`).
    pub tweak_elytra: bool,
    /// Animation smoothing (`enableAnimationSmoothing`).
    pub smoothing: bool,
    /// Legs keep their unsmoothed pose (`disableLegSmoothing`).
    pub disable_leg_smoothing: bool,
    /// `animationSmoothingSpeed` (0.01..1).
    pub smoothing_speed: f32,
    /// `HoldUpModes`.
    pub hold_up_mode: HoldUpMode,
    /// `HoldUpTarget`.
    pub hold_up_target: HoldUpTarget,
    /// `holdUpItemOffset` (-0.5..0.4).
    pub hold_up_item_offset: f32,
    /// `holdUpCameraOffset` (-0.3..0.6).
    pub hold_up_camera_offset: f32,
    /// Only the local player holds items up (`holdUpOnlySelf`).
    pub hold_up_only_self: bool,
    /// No items in the hands while in bed (`dontHoldItemsInBed`).
    pub dont_hold_items_in_bed: bool,
    /// `maxNormalAngle` (0..50).
    pub max_normal_angle: f32,
    /// `maxBlockingAngle` (0..50).
    pub max_blocking_angle: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            eat_drink: true,
            ladder: true,
            rotate_to_ladder: true,
            ladder_amplifier: 0.28,
            ladder_arm_height: 1.55,
            ladder_arm_speed: 2.2,
            boat: true,
            item_swap: true,
            burning: true,
            freezing: true,
            crawling: true,
            sleep: true,
            maps: true,
            offhand_hiding: true,
            holding_items: DEFAULT_HOLDING.iter().map(|s| s.to_string()).collect(),
            lantern_items: DEFAULT_LANTERNS.iter().map(|s| s.to_string()).collect(),
            animate_lanterns: true,
            hug: false,
            pet: true,
            naruto: false,
            falling: false,
            horse: true,
            horse_leg: false,
            rotation_lock: true,
            rotation_mode: RotationLock::None,
            limit_rotation_fp: true,
            rotation_everyone: false,
            clamp_crossbow: false,
            tweak_elytra: true,
            smoothing: true,
            disable_leg_smoothing: false,
            smoothing_speed: 0.25,
            hold_up_mode: HoldUpMode::Config,
            hold_up_target: HoldUpTarget::Camera,
            hold_up_item_offset: 0.0,
            hold_up_camera_offset: 0.1,
            hold_up_only_self: false,
            dont_hold_items_in_bed: true,
            max_normal_angle: 50.0,
            max_blocking_angle: 15.0,
        }
    }
}

fn is_on(read: &impl Fn(&str) -> Option<String>, key: &str, def: bool) -> bool {
    read(key).map_or(def, |v| v != "false")
}
fn list(read: &impl Fn(&str) -> Option<String>, key: &str, def: &[&str]) -> Vec<String> {
    match read(key) {
        Some(v) => v
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        None => def.iter().map(|s| s.to_string()).collect(),
    }
}
fn number(read: &impl Fn(&str) -> Option<String>, key: &str, def: f32) -> f32 {
    read(key).and_then(|v| v.parse().ok()).unwrap_or(def)
}
fn round_step(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let v = v.clamp(min, max);
    let steps = ((v - min) / step).round();
    ((min + steps * step).clamp(min, max) * 100.0).round() / 100.0
}

impl Settings {
    /// `false` turns the animation off; anything else (or nothing) keeps it.
    pub fn load(read: impl Fn(&str) -> Option<String>) -> Self {
        let d = Self::default();
        Self {
            enabled: is_on(&read, KEY_ON, d.enabled),
            eat_drink: is_on(&read, KEY_EAT, d.eat_drink),
            ladder: is_on(&read, KEY_LADDER, d.ladder),
            rotate_to_ladder: is_on(&read, KEY_ROTATE_LADDER, d.rotate_to_ladder),
            ladder_amplifier: round_step(
                number(&read, KEY_LADDER_AMP, d.ladder_amplifier),
                0.05,
                0.6,
                0.02,
            ),
            ladder_arm_height: round_step(
                number(&read, KEY_LADDER_HEIGHT, d.ladder_arm_height),
                0.8,
                3.2,
                0.2,
            ),
            ladder_arm_speed: round_step(
                number(&read, KEY_LADDER_SPEED, d.ladder_arm_speed),
                0.5,
                4.5,
                0.25,
            ),
            boat: is_on(&read, KEY_BOAT, d.boat),
            item_swap: is_on(&read, KEY_SWAP, d.item_swap),
            burning: is_on(&read, KEY_BURN, d.burning),
            freezing: is_on(&read, KEY_FREEZE, d.freezing),
            crawling: is_on(&read, KEY_CRAWL, d.crawling),
            sleep: is_on(&read, KEY_SLEEP, d.sleep),
            maps: is_on(&read, KEY_MAPS, d.maps),
            offhand_hiding: is_on(&read, KEY_BOW_FIXES, d.offhand_hiding),
            holding_items: list(&read, KEY_HOLDING, DEFAULT_HOLDING),
            lantern_items: list(&read, KEY_LANTERNS, DEFAULT_LANTERNS),
            animate_lanterns: is_on(&read, KEY_ANIMATE_LANTERNS, d.animate_lanterns),
            hug: is_on(&read, KEY_HUG, d.hug),
            pet: is_on(&read, KEY_PET, d.pet),
            naruto: is_on(&read, KEY_NARUTO, d.naruto),
            falling: is_on(&read, KEY_FALLING, d.falling),
            horse: is_on(&read, KEY_HORSE, d.horse),
            horse_leg: is_on(&read, KEY_HORSE_LEG, d.horse_leg),
            rotation_lock: is_on(&read, KEY_ROTATION, d.rotation_lock),
            rotation_mode: match read(KEY_ROTATION_MODE).as_deref() {
                Some("FIXED") => RotationLock::Fixed,
                Some("SMOOTH") => RotationLock::Smooth,
                _ => RotationLock::None,
            },
            limit_rotation_fp: is_on(&read, KEY_LIMIT_FP, d.limit_rotation_fp),
            rotation_everyone: is_on(&read, KEY_ROTATION_EVERYONE, d.rotation_everyone),
            clamp_crossbow: is_on(&read, KEY_CLAMP, d.clamp_crossbow),
            tweak_elytra: is_on(&read, KEY_ELYTRA, d.tweak_elytra),
            smoothing: is_on(&read, KEY_SMOOTHING, d.smoothing),
            disable_leg_smoothing: is_on(&read, KEY_DISABLE_LEG_SMOOTHING, d.disable_leg_smoothing),
            smoothing_speed: round_step(
                number(&read, KEY_SMOOTHING_SPEED, d.smoothing_speed),
                0.05,
                1.0,
                0.05,
            ),
            hold_up_mode: match read(KEY_HOLD_MODE).as_deref() {
                Some("ALL") => HoldUpMode::All,
                Some("NONE") => HoldUpMode::None,
                Some("CONFIG_INVERTED") => HoldUpMode::ConfigInverted,
                _ => HoldUpMode::Config,
            },
            hold_up_target: match read(KEY_HOLD_TARGET).as_deref() {
                Some("NONE") => HoldUpTarget::None,
                _ => HoldUpTarget::Camera,
            },
            hold_up_item_offset: round_step(
                number(&read, KEY_HOLD_ITEM_OFFSET, d.hold_up_item_offset),
                -0.6,
                0.5,
                0.05,
            ),
            hold_up_camera_offset: round_step(
                number(&read, KEY_HOLD_CAMERA_OFFSET, d.hold_up_camera_offset),
                -0.5,
                0.7,
                0.05,
            ),
            hold_up_only_self: is_on(&read, KEY_HOLD_ONLY_SELF, d.hold_up_only_self),
            dont_hold_items_in_bed: is_on(&read, KEY_DONT_HOLD_BED, d.dont_hold_items_in_bed),
            max_normal_angle: round_step(
                number(&read, KEY_MAX_NORMAL, d.max_normal_angle),
                5.0,
                60.0,
                1.0,
            ),
            max_blocking_angle: round_step(
                number(&read, KEY_MAX_BLOCKING, d.max_blocking_angle),
                5.0,
                60.0,
                1.0,
            ),
        }
    }

    pub fn saved(&self) -> Vec<(String, String)> {
        let f = |on: bool| if on { "true" } else { "false" }.into();
        let n = |v: f32| format!("{v}");
        let holding = self.holding_items.join(",");
        let lantern = self.lantern_items.join(",");
        vec![
            (KEY_ON.into(), f(self.enabled)),
            (KEY_EAT.into(), f(self.eat_drink)),
            (KEY_LADDER.into(), f(self.ladder)),
            (KEY_ROTATE_LADDER.into(), f(self.rotate_to_ladder)),
            (KEY_LADDER_AMP.into(), n(self.ladder_amplifier)),
            (KEY_LADDER_HEIGHT.into(), n(self.ladder_arm_height)),
            (KEY_LADDER_SPEED.into(), n(self.ladder_arm_speed)),
            (KEY_BOAT.into(), f(self.boat)),
            (KEY_SWAP.into(), f(self.item_swap)),
            (KEY_BURN.into(), f(self.burning)),
            (KEY_FREEZE.into(), f(self.freezing)),
            (KEY_CRAWL.into(), f(self.crawling)),
            (KEY_SLEEP.into(), f(self.sleep)),
            (KEY_MAPS.into(), f(self.maps)),
            (KEY_BOW_FIXES.into(), f(self.offhand_hiding)),
            (KEY_HOLDING.into(), holding),
            (KEY_LANTERNS.into(), lantern),
            (KEY_ANIMATE_LANTERNS.into(), f(self.animate_lanterns)),
            (KEY_HUG.into(), f(self.hug)),
            (KEY_PET.into(), f(self.pet)),
            (KEY_NARUTO.into(), f(self.naruto)),
            (KEY_FALLING.into(), f(self.falling)),
            (KEY_HORSE.into(), f(self.horse)),
            (KEY_HORSE_LEG.into(), f(self.horse_leg)),
            (KEY_ROTATION.into(), f(self.rotation_lock)),
            (
                KEY_ROTATION_MODE.into(),
                match self.rotation_mode {
                    RotationLock::None => "NONE",
                    RotationLock::Fixed => "FIXED",
                    RotationLock::Smooth => "SMOOTH",
                }
                .into(),
            ),
            (KEY_LIMIT_FP.into(), f(self.limit_rotation_fp)),
            (KEY_ROTATION_EVERYONE.into(), f(self.rotation_everyone)),
            (KEY_CLAMP.into(), f(self.clamp_crossbow)),
            (KEY_ELYTRA.into(), f(self.tweak_elytra)),
            (KEY_SMOOTHING.into(), f(self.smoothing)),
            (
                KEY_DISABLE_LEG_SMOOTHING.into(),
                f(self.disable_leg_smoothing),
            ),
            (KEY_SMOOTHING_SPEED.into(), n(self.smoothing_speed)),
            (
                KEY_HOLD_MODE.into(),
                match self.hold_up_mode {
                    HoldUpMode::Config => "CONFIG",
                    HoldUpMode::All => "ALL",
                    HoldUpMode::None => "NONE",
                    HoldUpMode::ConfigInverted => "CONFIG_INVERTED",
                }
                .into(),
            ),
            (
                KEY_HOLD_TARGET.into(),
                match self.hold_up_target {
                    HoldUpTarget::None => "NONE",
                    HoldUpTarget::Camera => "CAMERA",
                }
                .into(),
            ),
            (KEY_HOLD_ITEM_OFFSET.into(), n(self.hold_up_item_offset)),
            (KEY_HOLD_CAMERA_OFFSET.into(), n(self.hold_up_camera_offset)),
            (KEY_HOLD_ONLY_SELF.into(), f(self.hold_up_only_self)),
            (KEY_DONT_HOLD_BED.into(), f(self.dont_hold_items_in_bed)),
            (KEY_MAX_NORMAL.into(), n(self.max_normal_angle)),
            (KEY_MAX_BLOCKING.into(), n(self.max_blocking_angle)),
        ]
    }

    /// The value of the toggle `i` (the same order as `click`).
    pub fn get(&self, i: usize) -> bool {
        match i {
            0 => self.maps,
            1 => self.ladder,
            2 => self.rotate_to_ladder,
            3 => self.crawling,
            4 => self.eat_drink,
            5 => self.boat,
            6 => self.horse,
            7 => self.item_swap,
            8 => self.pet,
            9 => self.freezing,
            10 => self.clamp_crossbow,
            11 => self.burning,
            12 => self.smoothing,
            13 => self.disable_leg_smoothing,
            14 => self.limit_rotation_fp,
            15 => self.rotation_everyone,
            16 => self.rotation_lock,
            17 => self.animate_lanterns,
            18 => self.hold_up_only_self,
            19 => self.tweak_elytra,
            20 => self.dont_hold_items_in_bed,
            21 => self.sleep,
            22 => self.offhand_hiding,
            23 => self.naruto,
            24 => self.hug,
            25 => self.falling,
            26 => self.horse_leg,
            _ => false,
        }
    }

    /// Sets the toggle `i` (the same order as `click`).
    pub fn set(&mut self, i: usize, v: bool) {
        match i {
            0 => self.maps = v,
            1 => self.ladder = v,
            2 => self.rotate_to_ladder = v,
            3 => self.crawling = v,
            4 => self.eat_drink = v,
            5 => self.boat = v,
            6 => self.horse = v,
            7 => self.item_swap = v,
            8 => self.pet = v,
            9 => self.freezing = v,
            10 => self.clamp_crossbow = v,
            11 => self.burning = v,
            12 => self.smoothing = v,
            13 => self.disable_leg_smoothing = v,
            14 => self.limit_rotation_fp = v,
            15 => self.rotation_everyone = v,
            16 => self.rotation_lock = v,
            17 => self.animate_lanterns = v,
            18 => self.hold_up_only_self = v,
            19 => self.tweak_elytra = v,
            20 => self.dont_hold_items_in_bed = v,
            21 => self.sleep = v,
            22 => self.offhand_hiding = v,
            23 => self.naruto = v,
            24 => self.hug = v,
            25 => self.falling = v,
            26 => self.horse_leg = v,
            _ => {}
        }
    }

    /// Flips the toggle `i`.
    pub fn click(&mut self, i: usize) {
        let v = !self.get(i);
        self.set(i, v);
    }

    /// The slider `i`'s current value.
    pub fn slider(&self, i: usize) -> f32 {
        match i {
            0 => self.ladder_amplifier,
            1 => self.ladder_arm_height,
            2 => self.ladder_arm_speed,
            3 => self.smoothing_speed,
            4 => self.max_normal_angle,
            5 => self.max_blocking_angle,
            6 => self.hold_up_item_offset,
            7 => self.hold_up_camera_offset,
            _ => 0.0,
        }
    }

    /// Sets the slider `i`, snapped to its step.
    pub fn set_slider(&mut self, i: usize, v: f32) {
        let (min, max, step) = slider_range(i);
        let v = round_step(v, min, max, step);
        match i {
            0 => self.ladder_amplifier = v,
            1 => self.ladder_arm_height = v,
            2 => self.ladder_arm_speed = v,
            3 => self.smoothing_speed = v,
            4 => self.max_normal_angle = v,
            5 => self.max_blocking_angle = v,
            6 => self.hold_up_item_offset = v,
            7 => self.hold_up_camera_offset = v,
            _ => {}
        }
    }

    /// The choice `i`'s selected index.
    pub fn choice(&self, i: usize) -> usize {
        match i {
            0 => match self.rotation_mode {
                RotationLock::None => 0,
                RotationLock::Fixed => 1,
                RotationLock::Smooth => 2,
            },
            1 => match self.hold_up_mode {
                HoldUpMode::Config => 0,
                HoldUpMode::All => 1,
                HoldUpMode::None => 2,
                HoldUpMode::ConfigInverted => 3,
            },
            2 => match self.hold_up_target {
                HoldUpTarget::None => 0,
                HoldUpTarget::Camera => 1,
            },
            _ => 0,
        }
    }

    /// Selects the choice `i`'s value `n`.
    pub fn set_choice(&mut self, i: usize, n: usize) {
        match (i, n) {
            (0, 0) => self.rotation_mode = RotationLock::None,
            (0, 1) => self.rotation_mode = RotationLock::Fixed,
            (0, 2) => self.rotation_mode = RotationLock::Smooth,
            (1, 0) => self.hold_up_mode = HoldUpMode::Config,
            (1, 1) => self.hold_up_mode = HoldUpMode::All,
            (1, 2) => self.hold_up_mode = HoldUpMode::None,
            (1, 3) => self.hold_up_mode = HoldUpMode::ConfigInverted,
            (2, 0) => self.hold_up_target = HoldUpTarget::None,
            (2, 1) => self.hold_up_target = HoldUpTarget::Camera,
            _ => {}
        }
    }

    /// The next value of the choice `i`.
    pub fn cycle_choice(&mut self, i: usize) {
        let n = (self.choice(i) + 1) % choice_len(i);
        self.set_choice(i, n);
    }

    /// Back to the defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Toggle an item in the holding or lantern list.
    pub fn toggle_item(&mut self, lantern: bool, id: &str) {
        let list = if lantern {
            &mut self.lantern_items
        } else {
            &mut self.holding_items
        };
        if let Some(pos) = list.iter().position(|i| i == id) {
            list.remove(pos);
        } else {
            list.push(id.to_string());
        }
    }

    /// Check whether an item is selected in a given tab.
    pub fn item_on(&self, lantern: bool, id: &str) -> bool {
        let list = if lantern {
            &self.lantern_items
        } else {
            &self.holding_items
        };
        list.iter().any(|i| i == id)
    }

    /// The toggles' labels for page (`text.bodymotion.enable.*`).
    pub fn labels(&self, lang: &str) -> Vec<String> {
        let (on, off) = if russian(lang) {
            ("Вкл.", "Выкл.")
        } else {
            ("On", "Off")
        };
        (0..TOGGLE_COUNT)
            .map(|i| format!("{}: {}", name(i, lang), if self.get(i) { on } else { off }))
            .collect()
    }
}

/// The slider `i`'s (min, max, step), from the slider specs.
pub fn slider_range(i: usize) -> (f32, f32, f32) {
    match i {
        0 => (0.1, 0.5, 0.01),
        1 => (1.0, 3.0, 0.1),
        2 => (1.0, 4.0, 0.1),
        3 => (0.1, 1.0, 0.1),
        4 => (0.0, 50.0, 0.5),
        5 => (0.0, 50.0, 0.5),
        6 => (-0.5, 0.4, 0.1),
        7 => (-0.3, 0.6, 0.1),
        _ => (0.0, 1.0, 0.1),
    }
}

/// The number of values of the choice `i`.
pub fn choice_len(i: usize) -> usize {
    match i {
        0 => 3,
        1 => 4,
        2 => 2,
        _ => 1,
    }
}

/// A slider value rounded to two decimals: no
/// trailing zeros, comma in Russian.
pub fn number_text(v: f32, ru: bool) -> String {
    let mut s = format!("{v:.2}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" {
        s = "0".into();
    }
    if ru { s.replace('.', ",") } else { s }
}

/// The settings screen's strings: our `data/lang/<code>.json` files, compiled
/// in. A language we don't ship, or a key a file lacks, falls back to en_us.
pub fn russian(lang: &str) -> bool {
    lang.starts_with("ru")
}

/// Each language's file, byte for byte.
const LANG_FILES: &[(&str, &[u8])] = &[
    (
        "de_at",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Karten in der Welt",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Zeigt eine gehaltene Karte an den Händen des Spielers in der Welt",
    "text.bodymotion.enable.ladderanimation": "Kletter-Animation",
    "text.bodymotion.enable.ladderanimation.tooltip": "Bewegt Arme und Beine beim Klettern an Leitern",
    "text.bodymotion.enable.rotatetoladder": "Zur Leiter drehen",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Dreht den Körper beim Klettern zur Leiter",
    "text.bodymotion.enable.crawling": "Kriechen",
    "text.bodymotion.enable.crawling.tooltip": "Senkt den Körper beim Kriechen durch Lücken",
    "text.bodymotion.enable.eatdrinkanimation": "Essen und Trinken",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Führt Essen und Getränke in der Hand zum Mund",
    "text.bodymotion.enable.rowboatanimation": "Rudern im Boot",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Bewegt die Arme beim Rudern im Boot",
    "text.bodymotion.enable.horseanimation": "Pferdereiten",
    "text.bodymotion.enable.horseanimation.tooltip": "Hält die Zügel beim Reiten eines Pferdes",
    "text.bodymotion.enable.itemSwapAnimation": "Gegenstandstausch",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Spielt eine kleine Bewegung, wenn der gehaltene Gegenstand wechselt",
    "text.bodymotion.enable.petAnimation": "Tiere streicheln",
    "text.bodymotion.enable.petAnimation.tooltip": "Streichelt einen Wolf oder eine Katze, neben der man hockt",
    "text.bodymotion.enable.freezingAnimation": "Erfrieren",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Zittert und schlingt die Arme beim Erfrieren",
    "text.bodymotion.enable.clampCrossbowAnimations": "Armbrust-Ziellimit",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Begrenzt, wie weit der Körper beim Zielen mit einer Armbrust rotiert",
    "text.bodymotion.enable.burningAnimation": "Brennen",
    "text.bodymotion.enable.burningAnimation.tooltip": "Wedelt mit den Armen, während man brennt",
    "text.bodymotion.enable.animationsmoothing": "Weichere Animationen",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Macht Arm- und Beinbewegungen weicher, ohne ruckartige Sprünge",
    "text.bodymotion.disableLegSmoothing": "Beine nicht glätten",
    "text.bodymotion.disableLegSmoothing.tooltip": "Glättet die Bewegungen der Beine nicht",
    "text.bodymotion.enable.limitRotationLockToFP": "Nur Ich-Perspektive",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Wendet die Drehungssperre nur in der Ich-Perspektive an",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Sperre für alle Spieler",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Wendet die Drehungssperre auf alle Spieler an, nicht nur auf dich",
    "text.bodymotion.enable.rotationlocking": "Körperdrehung sperren",
    "text.bodymotion.enable.rotationlocking.tooltip": "Hält den Körper in die Richtung gedreht, in die der Kopf blickt",
    "text.bodymotion.animateLanterns": "Schwingende Laternen",
    "text.bodymotion.animateLanterns.tooltip": "Lässt Laternen in der Hand schwingen",
    "text.bodymotion.enable.holdUpOnlySelf": "Vorzeigen nur deiner Sachen",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Hochgehalten werden nur deine eigenen Gegenstände",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytren-Fixes",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Macht die Flugpose mit Elytren natürlicher",
    "text.bodymotion.enable.dontholditemsinbed": "Keine Gegenstände im Bett",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Räumt gehaltene Gegenstände beim Schlafen weg",
    "text.bodymotion.enable.freezearmsinbed": "Ruhige Arme im Bett",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Hält die Arme beim Schlafen still",
    "text.bodymotion.enable.offhandhiding": "Zweite Hand beim Bogen verstecken",
    "text.bodymotion.enable.offhandhiding.tooltip": "Versteckt den Gegenstand in der zweiten Hand, während du einen Bogen ziehst",
    "text.bodymotion.enable.narutoRunning": "Naruto-Lauf",
    "text.bodymotion.enable.narutoRunning.tooltip": "Lässt die Arme beim Sprinten hinter dem Körper schleifen, im Ninja-Stil",
    "text.bodymotion.enable.huggingAnimation": "Umarmen",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Umarmt einen anderen Spieler, an den man sich heranschleicht",
    "text.bodymotion.enable.fallingAnimation": "Fallen",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Streckt die Arme nach oben beim Fallen aus großer Höhe",
    "text.bodymotion.enable.enableHorseLegAnimation": "Pferdebein-Posen",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Posiert die Beine beim Reiten",
    "text.bodymotion.ladderAnimationAmplifier": "Armausschlag beim Klettern",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Wie weit die Arme beim Klettern ausschwingen",
    "text.bodymotion.ladderAnimationArmHeight": "Armhöhe beim Klettern",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Wie hoch die Arme beim Klettern reichen",
    "text.bodymotion.ladderAnimationArmSpeed": "Armtempo beim Klettern",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Wie schnell die Arme klettern",
    "text.bodymotion.smoothingSpeed": "Glättungsstärke",
    "text.bodymotion.smoothingSpeed.tooltip": "Wie stark die Animationen geglättet werden",
    "text.bodymotion.maxNormalAngle": "Normaler Körperwinkel",
    "text.bodymotion.maxNormalAngle.tooltip": "Der Winkel, unter dem der Körper normal zum Kopf steht",
    "text.bodymotion.maxBlockingAngle": "Körperwinkel beim Blocken",
    "text.bodymotion.maxBlockingAngle.tooltip": "Der Winkel, unter dem der Körper beim Blocken mit einem Schild steht",
    "text.bodymotion.holdUpItemOffset": "Versatz beim Vorzeigen",
    "text.bodymotion.holdUpItemOffset.tooltip": "Hebt oder senkt den vorgezeigten Gegenstand",
    "text.bodymotion.holdUpCameraOffset": "Versatz zur Kamera",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Bewegt den vorgezeigten Gegenstand zur Kamera oder von ihr weg",
    "text.bodymotion.rotationlock": "Körperdrehung",
    "text.bodymotion.rotationlock.tooltip": "Wie der Körper am Kopf festgehalten wird",
    "text.bodymotion.rotationlock.NONE": "Aus",
    "text.bodymotion.rotationlock.FIXED": "Fest",
    "text.bodymotion.rotationlock.SMOOTH": "Weich",
    "text.bodymotion.holdUpItemsMode": "Vorzeige-Modus",
    "text.bodymotion.holdUpItemsMode.tooltip": "Welche Gegenstände hochgehalten werden",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Nur die gewählten",
    "text.bodymotion.holdUpItemsMode.ALL": "Alle",
    "text.bodymotion.holdUpItemsMode.NONE": "Keine",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Alle außer den gewählten",
    "text.bodymotion.holdUpTarget": "Vorzeige-Ziel",
    "text.bodymotion.holdUpTarget.tooltip": "Wohin ein hochgehaltener Gegenstand zeigt",
    "text.bodymotion.holdUpTarget.NONE": "Keins",
    "text.bodymotion.holdUpTarget.CAMERA": "Kamera",
    "text.bodymotion.line.animations": "Animationen",
    "text.bodymotion.line.smoothing": "Glättung",
    "text.bodymotion.line.rotation": "Drehung",
    "text.bodymotion.line.rotationAngle": "Körperwinkel",
    "text.bodymotion.line.holdup": "Vorzeigen",
    "text.bodymotion.line.fixes": "Korrekturen",
    "text.bodymotion.line.fun": "Spaß",
    "text.bodymotion.tab.settings": "Einstellungen",
    "text.bodymotion.tab.holdup": "Vorzeigen",
    "text.bodymotion.tab.lantern": "Laternen"
}
"##.as_bytes(),
    ),
    (
        "de_ch",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Karten in der Welt",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Zeigt eine gehaltene Karte an den Händen des Spielers in der Welt",
    "text.bodymotion.enable.ladderanimation": "Kletter-Animation",
    "text.bodymotion.enable.ladderanimation.tooltip": "Bewegt Arme und Beine beim Klettern an Leitern",
    "text.bodymotion.enable.rotatetoladder": "Zur Leiter drehen",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Dreht den Körper beim Klettern zur Leiter",
    "text.bodymotion.enable.crawling": "Kriechen",
    "text.bodymotion.enable.crawling.tooltip": "Senkt den Körper beim Kriechen durch Lücken",
    "text.bodymotion.enable.eatdrinkanimation": "Essen und Trinken",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Führt Essen und Getränke in der Hand zum Mund",
    "text.bodymotion.enable.rowboatanimation": "Rudern im Boot",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Bewegt die Arme beim Rudern im Boot",
    "text.bodymotion.enable.horseanimation": "Pferdereiten",
    "text.bodymotion.enable.horseanimation.tooltip": "Hält die Zügel beim Reiten eines Pferdes",
    "text.bodymotion.enable.itemSwapAnimation": "Gegenstandstausch",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Spielt eine kleine Bewegung, wenn der gehaltene Gegenstand wechselt",
    "text.bodymotion.enable.petAnimation": "Tiere streicheln",
    "text.bodymotion.enable.petAnimation.tooltip": "Streichelt einen Wolf oder eine Katze, neben der man hockt",
    "text.bodymotion.enable.freezingAnimation": "Erfrieren",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Zittert und schlingt die Arme beim Erfrieren",
    "text.bodymotion.enable.clampCrossbowAnimations": "Armbrust-Ziellimit",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Begrenzt, wie weit der Körper beim Zielen mit einer Armbrust rotiert",
    "text.bodymotion.enable.burningAnimation": "Brennen",
    "text.bodymotion.enable.burningAnimation.tooltip": "Wedelt mit den Armen, während man brennt",
    "text.bodymotion.enable.animationsmoothing": "Weichere Animationen",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Macht Arm- und Beinbewegungen weicher, ohne ruckartige Sprünge",
    "text.bodymotion.disableLegSmoothing": "Beine nicht glätten",
    "text.bodymotion.disableLegSmoothing.tooltip": "Glättet die Bewegungen der Beine nicht",
    "text.bodymotion.enable.limitRotationLockToFP": "Nur Ich-Perspektive",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Wendet die Drehungssperre nur in der Ich-Perspektive an",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Sperre für alle Spieler",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Wendet die Drehungssperre auf alle Spieler an, nicht nur auf dich",
    "text.bodymotion.enable.rotationlocking": "Körperdrehung sperren",
    "text.bodymotion.enable.rotationlocking.tooltip": "Hält den Körper in die Richtung gedreht, in die der Kopf blickt",
    "text.bodymotion.animateLanterns": "Schwingende Laternen",
    "text.bodymotion.animateLanterns.tooltip": "Lässt Laternen in der Hand schwingen",
    "text.bodymotion.enable.holdUpOnlySelf": "Vorzeigen nur deiner Sachen",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Hochgehalten werden nur deine eigenen Gegenstände",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytren-Fixes",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Macht die Flugpose mit Elytren natürlicher",
    "text.bodymotion.enable.dontholditemsinbed": "Keine Gegenstände im Bett",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Räumt gehaltene Gegenstände beim Schlafen weg",
    "text.bodymotion.enable.freezearmsinbed": "Ruhige Arme im Bett",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Hält die Arme beim Schlafen still",
    "text.bodymotion.enable.offhandhiding": "Zweite Hand beim Bogen verstecken",
    "text.bodymotion.enable.offhandhiding.tooltip": "Versteckt den Gegenstand in der zweiten Hand, während du einen Bogen ziehst",
    "text.bodymotion.enable.narutoRunning": "Naruto-Lauf",
    "text.bodymotion.enable.narutoRunning.tooltip": "Lässt die Arme beim Sprinten hinter dem Körper schleifen, im Ninja-Stil",
    "text.bodymotion.enable.huggingAnimation": "Umarmen",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Umarmt einen anderen Spieler, an den man sich heranschleicht",
    "text.bodymotion.enable.fallingAnimation": "Fallen",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Streckt die Arme nach oben beim Fallen aus grosser Höhe",
    "text.bodymotion.enable.enableHorseLegAnimation": "Pferdebein-Posen",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Posiert die Beine beim Reiten",
    "text.bodymotion.ladderAnimationAmplifier": "Armausschlag beim Klettern",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Wie weit die Arme beim Klettern ausschwingen",
    "text.bodymotion.ladderAnimationArmHeight": "Armhöhe beim Klettern",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Wie hoch die Arme beim Klettern reichen",
    "text.bodymotion.ladderAnimationArmSpeed": "Armtempo beim Klettern",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Wie schnell die Arme klettern",
    "text.bodymotion.smoothingSpeed": "Glättungsstärke",
    "text.bodymotion.smoothingSpeed.tooltip": "Wie stark die Animationen geglättet werden",
    "text.bodymotion.maxNormalAngle": "Normaler Körperwinkel",
    "text.bodymotion.maxNormalAngle.tooltip": "Der Winkel, unter dem der Körper normal zum Kopf steht",
    "text.bodymotion.maxBlockingAngle": "Körperwinkel beim Blocken",
    "text.bodymotion.maxBlockingAngle.tooltip": "Der Winkel, unter dem der Körper beim Blocken mit einem Schild steht",
    "text.bodymotion.holdUpItemOffset": "Versatz beim Vorzeigen",
    "text.bodymotion.holdUpItemOffset.tooltip": "Hebt oder senkt den vorgezeigten Gegenstand",
    "text.bodymotion.holdUpCameraOffset": "Versatz zur Kamera",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Bewegt den vorgezeigten Gegenstand zur Kamera oder von ihr weg",
    "text.bodymotion.rotationlock": "Körperdrehung",
    "text.bodymotion.rotationlock.tooltip": "Wie der Körper am Kopf festgehalten wird",
    "text.bodymotion.rotationlock.NONE": "Aus",
    "text.bodymotion.rotationlock.FIXED": "Fest",
    "text.bodymotion.rotationlock.SMOOTH": "Weich",
    "text.bodymotion.holdUpItemsMode": "Vorzeige-Modus",
    "text.bodymotion.holdUpItemsMode.tooltip": "Welche Gegenstände hochgehalten werden",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Nur die gewählten",
    "text.bodymotion.holdUpItemsMode.ALL": "Alle",
    "text.bodymotion.holdUpItemsMode.NONE": "Keine",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Alle ausser den gewählten",
    "text.bodymotion.holdUpTarget": "Vorzeige-Ziel",
    "text.bodymotion.holdUpTarget.tooltip": "Wohin ein hochgehaltener Gegenstand zeigt",
    "text.bodymotion.holdUpTarget.NONE": "Keins",
    "text.bodymotion.holdUpTarget.CAMERA": "Kamera",
    "text.bodymotion.line.animations": "Animationen",
    "text.bodymotion.line.smoothing": "Glättung",
    "text.bodymotion.line.rotation": "Drehung",
    "text.bodymotion.line.rotationAngle": "Körperwinkel",
    "text.bodymotion.line.holdup": "Vorzeigen",
    "text.bodymotion.line.fixes": "Korrekturen",
    "text.bodymotion.line.fun": "Spass",
    "text.bodymotion.tab.settings": "Einstellungen",
    "text.bodymotion.tab.holdup": "Vorzeigen",
    "text.bodymotion.tab.lantern": "Laternen"
}
"##.as_bytes(),
    ),
    (
        "de_de",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Karten in der Welt",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Zeigt eine gehaltene Karte an den Händen des Spielers in der Welt",
    "text.bodymotion.enable.ladderanimation": "Kletter-Animation",
    "text.bodymotion.enable.ladderanimation.tooltip": "Bewegt Arme und Beine beim Klettern an Leitern",
    "text.bodymotion.enable.rotatetoladder": "Zur Leiter drehen",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Dreht den Körper beim Klettern zur Leiter",
    "text.bodymotion.enable.crawling": "Kriechen",
    "text.bodymotion.enable.crawling.tooltip": "Senkt den Körper beim Kriechen durch Lücken",
    "text.bodymotion.enable.eatdrinkanimation": "Essen und Trinken",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Führt Essen und Getränke in der Hand zum Mund",
    "text.bodymotion.enable.rowboatanimation": "Rudern im Boot",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Bewegt die Arme beim Rudern im Boot",
    "text.bodymotion.enable.horseanimation": "Pferdereiten",
    "text.bodymotion.enable.horseanimation.tooltip": "Hält die Zügel beim Reiten eines Pferdes",
    "text.bodymotion.enable.itemSwapAnimation": "Gegenstandstausch",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Spielt eine kleine Bewegung, wenn der gehaltene Gegenstand wechselt",
    "text.bodymotion.enable.petAnimation": "Tiere streicheln",
    "text.bodymotion.enable.petAnimation.tooltip": "Streichelt einen Wolf oder eine Katze, neben der man hockt",
    "text.bodymotion.enable.freezingAnimation": "Erfrieren",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Zittert und schlingt die Arme beim Erfrieren",
    "text.bodymotion.enable.clampCrossbowAnimations": "Armbrust-Ziellimit",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Begrenzt, wie weit der Körper beim Zielen mit einer Armbrust rotiert",
    "text.bodymotion.enable.burningAnimation": "Brennen",
    "text.bodymotion.enable.burningAnimation.tooltip": "Wedelt mit den Armen, während man brennt",
    "text.bodymotion.enable.animationsmoothing": "Weichere Animationen",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Macht Arm- und Beinbewegungen weicher, ohne ruckartige Sprünge",
    "text.bodymotion.disableLegSmoothing": "Beine nicht glätten",
    "text.bodymotion.disableLegSmoothing.tooltip": "Glättet die Bewegungen der Beine nicht",
    "text.bodymotion.enable.limitRotationLockToFP": "Nur Ich-Perspektive",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Wendet die Drehungssperre nur in der Ich-Perspektive an",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Sperre für alle Spieler",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Wendet die Drehungssperre auf alle Spieler an, nicht nur auf dich",
    "text.bodymotion.enable.rotationlocking": "Körperdrehung sperren",
    "text.bodymotion.enable.rotationlocking.tooltip": "Hält den Körper in die Richtung gedreht, in die der Kopf blickt",
    "text.bodymotion.animateLanterns": "Schwingende Laternen",
    "text.bodymotion.animateLanterns.tooltip": "Lässt Laternen in der Hand schwingen",
    "text.bodymotion.enable.holdUpOnlySelf": "Vorzeigen nur deiner Sachen",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Hochgehalten werden nur deine eigenen Gegenstände",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytren-Fixes",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Macht die Flugpose mit Elytren natürlicher",
    "text.bodymotion.enable.dontholditemsinbed": "Keine Gegenstände im Bett",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Räumt gehaltene Gegenstände beim Schlafen weg",
    "text.bodymotion.enable.freezearmsinbed": "Ruhige Arme im Bett",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Hält die Arme beim Schlafen still",
    "text.bodymotion.enable.offhandhiding": "Zweite Hand beim Bogen verstecken",
    "text.bodymotion.enable.offhandhiding.tooltip": "Versteckt den Gegenstand in der zweiten Hand, während du einen Bogen ziehst",
    "text.bodymotion.enable.narutoRunning": "Naruto-Lauf",
    "text.bodymotion.enable.narutoRunning.tooltip": "Lässt die Arme beim Sprinten hinter dem Körper schleifen, im Ninja-Stil",
    "text.bodymotion.enable.huggingAnimation": "Umarmen",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Umarmt einen anderen Spieler, an den man sich heranschleicht",
    "text.bodymotion.enable.fallingAnimation": "Fallen",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Streckt die Arme nach oben beim Fallen aus großer Höhe",
    "text.bodymotion.enable.enableHorseLegAnimation": "Pferdebein-Posen",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Posiert die Beine beim Reiten",
    "text.bodymotion.ladderAnimationAmplifier": "Armausschlag beim Klettern",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Wie weit die Arme beim Klettern ausschwingen",
    "text.bodymotion.ladderAnimationArmHeight": "Armhöhe beim Klettern",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Wie hoch die Arme beim Klettern reichen",
    "text.bodymotion.ladderAnimationArmSpeed": "Armtempo beim Klettern",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Wie schnell die Arme klettern",
    "text.bodymotion.smoothingSpeed": "Glättungsstärke",
    "text.bodymotion.smoothingSpeed.tooltip": "Wie stark die Animationen geglättet werden",
    "text.bodymotion.maxNormalAngle": "Normaler Körperwinkel",
    "text.bodymotion.maxNormalAngle.tooltip": "Der Winkel, unter dem der Körper normal zum Kopf steht",
    "text.bodymotion.maxBlockingAngle": "Körperwinkel beim Blocken",
    "text.bodymotion.maxBlockingAngle.tooltip": "Der Winkel, unter dem der Körper beim Blocken mit einem Schild steht",
    "text.bodymotion.holdUpItemOffset": "Versatz beim Vorzeigen",
    "text.bodymotion.holdUpItemOffset.tooltip": "Hebt oder senkt den vorgezeigten Gegenstand",
    "text.bodymotion.holdUpCameraOffset": "Versatz zur Kamera",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Bewegt den vorgezeigten Gegenstand zur Kamera oder von ihr weg",
    "text.bodymotion.rotationlock": "Körperdrehung",
    "text.bodymotion.rotationlock.tooltip": "Wie der Körper am Kopf festgehalten wird",
    "text.bodymotion.rotationlock.NONE": "Aus",
    "text.bodymotion.rotationlock.FIXED": "Fest",
    "text.bodymotion.rotationlock.SMOOTH": "Weich",
    "text.bodymotion.holdUpItemsMode": "Vorzeige-Modus",
    "text.bodymotion.holdUpItemsMode.tooltip": "Welche Gegenstände hochgehalten werden",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Nur die gewählten",
    "text.bodymotion.holdUpItemsMode.ALL": "Alle",
    "text.bodymotion.holdUpItemsMode.NONE": "Keine",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Alle außer den gewählten",
    "text.bodymotion.holdUpTarget": "Vorzeige-Ziel",
    "text.bodymotion.holdUpTarget.tooltip": "Wohin ein hochgehaltener Gegenstand zeigt",
    "text.bodymotion.holdUpTarget.NONE": "Keins",
    "text.bodymotion.holdUpTarget.CAMERA": "Kamera",
    "text.bodymotion.line.animations": "Animationen",
    "text.bodymotion.line.smoothing": "Glättung",
    "text.bodymotion.line.rotation": "Drehung",
    "text.bodymotion.line.rotationAngle": "Körperwinkel",
    "text.bodymotion.line.holdup": "Vorzeigen",
    "text.bodymotion.line.fixes": "Korrekturen",
    "text.bodymotion.line.fun": "Spaß",
    "text.bodymotion.tab.settings": "Einstellungen",
    "text.bodymotion.tab.holdup": "Vorzeigen",
    "text.bodymotion.tab.lantern": "Laternen"
}
"##.as_bytes(),
    ),
    (
        "en_us",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Maps In The World",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Shows a held map on the player's hands in third person",
    "text.bodymotion.enable.ladderanimation": "Climbing Animation",
    "text.bodymotion.enable.ladderanimation.tooltip": "Moves the arms and legs while climbing ladders",
    "text.bodymotion.enable.rotatetoladder": "Face The Ladder",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Turns the body toward the ladder while climbing",
    "text.bodymotion.enable.crawling": "Crawling",
    "text.bodymotion.enable.crawling.tooltip": "Leans the body down while crawling through gaps",
    "text.bodymotion.enable.eatdrinkanimation": "Eating And Drinking",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Brings held food and drinks up to the mouth",
    "text.bodymotion.enable.rowboatanimation": "Rowing Boats",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Moves the arms while rowing a boat",
    "text.bodymotion.enable.horseanimation": "Horse Riding",
    "text.bodymotion.enable.horseanimation.tooltip": "Holds the reins while riding a horse",
    "text.bodymotion.enable.itemSwapAnimation": "Item Swap Motion",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Plays a small motion when the held item changes",
    "text.bodymotion.enable.petAnimation": "Petting Animals",
    "text.bodymotion.enable.petAnimation.tooltip": "Strokes a wolf or cat you crouch down next to",
    "text.bodymotion.enable.freezingAnimation": "Freezing",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Shivers and hugs the arms while freezing",
    "text.bodymotion.enable.clampCrossbowAnimations": "Crossbow Aim Limit",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Limits how far the body turns while aiming a crossbow",
    "text.bodymotion.enable.burningAnimation": "Burning",
    "text.bodymotion.enable.burningAnimation.tooltip": "Waves the arms while on fire",
    "text.bodymotion.enable.animationsmoothing": "Animation Smoothing",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Softens arm and leg movements so they look less snappy",
    "text.bodymotion.disableLegSmoothing": "No Leg Smoothing",
    "text.bodymotion.disableLegSmoothing.tooltip": "Leaves the legs out of animation smoothing",
    "text.bodymotion.enable.limitRotationLockToFP": "First Person Only",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Applies the rotation lock only in first person",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Lock Every Player",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Applies the rotation lock to all players, not just you",
    "text.bodymotion.enable.rotationlocking": "Lock Body Rotation",
    "text.bodymotion.enable.rotationlocking.tooltip": "Keeps the body turned toward where the head looks",
    "text.bodymotion.animateLanterns": "Swinging Lanterns",
    "text.bodymotion.animateLanterns.tooltip": "Lets held lanterns swing in the hand",
    "text.bodymotion.enable.holdUpOnlySelf": "Hold Up Only Your Items",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Only your own held items are raised up to show off",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytra Tweaks",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Makes the gliding pose with an elytra look more natural",
    "text.bodymotion.enable.dontholditemsinbed": "No Items In Bed",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Puts held items away while sleeping",
    "text.bodymotion.enable.freezearmsinbed": "Still Arms In Bed",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Keeps the arms resting while sleeping",
    "text.bodymotion.enable.offhandhiding": "Hide Offhand While Drawing A Bow",
    "text.bodymotion.enable.offhandhiding.tooltip": "Hides the second-hand item while you draw a bow",
    "text.bodymotion.enable.narutoRunning": "Naruto Running",
    "text.bodymotion.enable.narutoRunning.tooltip": "Trails the arms behind while sprinting, ninja style",
    "text.bodymotion.enable.huggingAnimation": "Hugging",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Embraces another player you sneak up to",
    "text.bodymotion.enable.fallingAnimation": "Falling",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Raises the arms while falling from high up",
    "text.bodymotion.enable.enableHorseLegAnimation": "Horse Leg Poses",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Poses the legs while riding a horse",
    "text.bodymotion.ladderAnimationAmplifier": "Climb Arm Swing",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "How far the arms swing while climbing",
    "text.bodymotion.ladderAnimationArmHeight": "Climb Arm Reach",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "How high the arms reach while climbing",
    "text.bodymotion.ladderAnimationArmSpeed": "Climb Arm Speed",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "How fast the arms climb",
    "text.bodymotion.smoothingSpeed": "Smoothing Strength",
    "text.bodymotion.smoothingSpeed.tooltip": "How strongly the animations are smoothed",
    "text.bodymotion.maxNormalAngle": "Normal Angle",
    "text.bodymotion.maxNormalAngle.tooltip": "The angle the body keeps to the head in normal play",
    "text.bodymotion.maxBlockingAngle": "Blocking Angle",
    "text.bodymotion.maxBlockingAngle.tooltip": "The angle the body keeps while blocking with a shield",
    "text.bodymotion.holdUpItemOffset": "Hold Up Item Offset",
    "text.bodymotion.holdUpItemOffset.tooltip": "Moves the held-up item up or down",
    "text.bodymotion.holdUpCameraOffset": "Hold Up Camera Offset",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Moves the held-up item toward or away from the camera",
    "text.bodymotion.rotationlock": "Body Rotation",
    "text.bodymotion.rotationlock.tooltip": "How the body is locked to the head",
    "text.bodymotion.rotationlock.NONE": "Off",
    "text.bodymotion.rotationlock.FIXED": "Fixed",
    "text.bodymotion.rotationlock.SMOOTH": "Smooth",
    "text.bodymotion.holdUpItemsMode": "Hold Up Mode",
    "text.bodymotion.holdUpItemsMode.tooltip": "Which held items are raised up to show off",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Only Chosen",
    "text.bodymotion.holdUpItemsMode.ALL": "Everything",
    "text.bodymotion.holdUpItemsMode.NONE": "Nothing",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Everything But Chosen",
    "text.bodymotion.holdUpTarget": "Hold Up Target",
    "text.bodymotion.holdUpTarget.tooltip": "Where a held-up item points",
    "text.bodymotion.holdUpTarget.NONE": "None",
    "text.bodymotion.holdUpTarget.CAMERA": "Camera",
    "text.bodymotion.line.animations": "Animations",
    "text.bodymotion.line.smoothing": "Smoothing",
    "text.bodymotion.line.rotation": "Rotation",
    "text.bodymotion.line.rotationAngle": "Body Angles",
    "text.bodymotion.line.holdup": "Hold Up Items",
    "text.bodymotion.line.fixes": "Fixes",
    "text.bodymotion.line.fun": "Fun",
    "text.bodymotion.tab.settings": "Settings",
    "text.bodymotion.tab.holdup": "Hold Up Items",
    "text.bodymotion.tab.lantern": "Lanterns"
}
"##.as_bytes(),
    ),
    (
        "fr_fr",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Cartes dans le monde",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Affiche la carte tenue sur les mains du joueur à la troisième personne",
    "text.bodymotion.enable.ladderanimation": "Animation d'escalade",
    "text.bodymotion.enable.ladderanimation.tooltip": "Bouge les bras et les jambes pendant la montée aux échelles",
    "text.bodymotion.enable.rotatetoladder": "Regarder l'échelle",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Tourne le corps vers l'échelle pendant la montée",
    "text.bodymotion.enable.crawling": "Rampement",
    "text.bodymotion.enable.crawling.tooltip": "Baisse le corps pendant le rampement dans les passages étroits",
    "text.bodymotion.enable.eatdrinkanimation": "Manger et boire",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Porte la nourriture et les boissons tenues à la bouche",
    "text.bodymotion.enable.rowboatanimation": "Ramer en bateau",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Bouge les bras pendant qu'on rame",
    "text.bodymotion.enable.horseanimation": "Équitation",
    "text.bodymotion.enable.horseanimation.tooltip": "Tient les rênes à cheval",
    "text.bodymotion.enable.itemSwapAnimation": "Changement d'objet",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Joue un petit mouvement quand l'objet tenu change",
    "text.bodymotion.enable.petAnimation": "Caresser les animaux",
    "text.bodymotion.enable.petAnimation.tooltip": "Caresse un loup ou un chat accroupi à côté",
    "text.bodymotion.enable.freezingAnimation": "Gel",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Frissonne et serre les bras en gelant",
    "text.bodymotion.enable.clampCrossbowAnimations": "Limite de visée à l'arbalète",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Limite la rotation du corps pendant la visée à l'arbalète",
    "text.bodymotion.enable.burningAnimation": "Feu",
    "text.bodymotion.enable.burningAnimation.tooltip": "Agite les bras quand on brûle",
    "text.bodymotion.enable.animationsmoothing": "Lissage des animations",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Rend les mouvements des bras et des jambes plus souples, sans à-coups",
    "text.bodymotion.disableLegSmoothing": "Jambes sans lissage",
    "text.bodymotion.disableLegSmoothing.tooltip": "Ne lisse pas les mouvements des jambes",
    "text.bodymotion.enable.limitRotationLockToFP": "Première personne seulement",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Applique le verrou de rotation seulement à la première personne",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Verrou pour tout le monde",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Applique le verrou de rotation à tous les joueurs, pas qu'à vous",
    "text.bodymotion.enable.rotationlocking": "Verrou de rotation du corps",
    "text.bodymotion.enable.rotationlocking.tooltip": "Garde le corps tourné vers où regarde la tête",
    "text.bodymotion.animateLanterns": "Lanterne qui se balance",
    "text.bodymotion.animateLanterns.tooltip": "Fait osciller les lanternes tenues en main",
    "text.bodymotion.enable.holdUpOnlySelf": "Montrer seulement vos objets",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Seuls vos propres objets sont levés pour être montrés",
    "text.bodymotion.enable.tweakElytraAnimation": "Ajustements des élytres",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Rend la pose en vol avec élytres plus naturelle",
    "text.bodymotion.enable.dontholditemsinbed": "Pas d'objets au lit",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Range les objets tenus pendant le sommeil",
    "text.bodymotion.enable.freezearmsinbed": "Bras au repos au lit",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Garde les bras immobiles pendant le sommeil",
    "text.bodymotion.enable.offhandhiding": "Cacher la seconde main avec l'arc",
    "text.bodymotion.enable.offhandhiding.tooltip": "Cache l'objet de la seconde main pendant que vous bandez un arc",
    "text.bodymotion.enable.narutoRunning": "Course de Naruto",
    "text.bodymotion.enable.narutoRunning.tooltip": "Laisse les bras derrière en sprintant, à la ninja",
    "text.bodymotion.enable.huggingAnimation": "Câlin",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Fait un câlin à un autre joueur que vous avez approché en s'accroupissant",
    "text.bodymotion.enable.fallingAnimation": "Chute",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Lève les bras pendant une chute de haut",
    "text.bodymotion.enable.enableHorseLegAnimation": "Poses des jambes à cheval",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Pose les jambes à cheval",
    "text.bodymotion.ladderAnimationAmplifier": "Amplitude des bras à l'échelle",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Jusqu'où les bras balancent pendant la montée",
    "text.bodymotion.ladderAnimationArmHeight": "Hauteur des bras à l'échelle",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Jusqu'à quelle hauteur les bras montent",
    "text.bodymotion.ladderAnimationArmSpeed": "Vitesse des bras à l'échelle",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "À quelle vitesse les bras montent",
    "text.bodymotion.smoothingSpeed": "Force du lissage",
    "text.bodymotion.smoothingSpeed.tooltip": "À quel point les animations sont lissées",
    "text.bodymotion.maxNormalAngle": "Angle normal",
    "text.bodymotion.maxNormalAngle.tooltip": "L'angle du corps par rapport à la tête en jeu normal",
    "text.bodymotion.maxBlockingAngle": "Angle en bloquant",
    "text.bodymotion.maxBlockingAngle.tooltip": "L'angle du corps pendant un blocage au bouclier",
    "text.bodymotion.holdUpItemOffset": "Décalage de l'objet montré",
    "text.bodymotion.holdUpItemOffset.tooltip": "Monte ou descend l'objet levé",
    "text.bodymotion.holdUpCameraOffset": "Décalage caméra",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Rapproche ou éloigne l'objet levé de la caméra",
    "text.bodymotion.rotationlock": "Rotation du corps",
    "text.bodymotion.rotationlock.tooltip": "Comment le corps est verrouillé sur la tête",
    "text.bodymotion.rotationlock.NONE": "Aucun",
    "text.bodymotion.rotationlock.FIXED": "Fixe",
    "text.bodymotion.rotationlock.SMOOTH": "Fluide",
    "text.bodymotion.holdUpItemsMode": "Mode de démonstration",
    "text.bodymotion.holdUpItemsMode.tooltip": "Quels objets sont levés pour être montrés",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Seulement les choisis",
    "text.bodymotion.holdUpItemsMode.ALL": "Tout",
    "text.bodymotion.holdUpItemsMode.NONE": "Rien",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Tout sauf les choisis",
    "text.bodymotion.holdUpTarget": "Cible de démonstration",
    "text.bodymotion.holdUpTarget.tooltip": "Vers quoi l'objet levé est pointé",
    "text.bodymotion.holdUpTarget.NONE": "Nulle part",
    "text.bodymotion.holdUpTarget.CAMERA": "La caméra",
    "text.bodymotion.line.animations": "Animations",
    "text.bodymotion.line.smoothing": "Lissage",
    "text.bodymotion.line.rotation": "Rotation",
    "text.bodymotion.line.rotationAngle": "Angles du corps",
    "text.bodymotion.line.holdup": "Objets montrés",
    "text.bodymotion.line.fixes": "Corrections",
    "text.bodymotion.line.fun": "Fun",
    "text.bodymotion.tab.settings": "Réglages",
    "text.bodymotion.tab.holdup": "Objets montrés",
    "text.bodymotion.tab.lantern": "Lanternes"
}
"##.as_bytes(),
    ),
    (
        "pl_pl",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Mapy w świecie",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Pokazuje trzymaną mapę na rękach gracza z trzeciej osoby",
    "text.bodymotion.enable.ladderanimation": "Animacja wspinania",
    "text.bodymotion.enable.ladderanimation.tooltip": "Porusza rękami i nogami podczas wspinania po drabinach",
    "text.bodymotion.enable.rotatetoladder": "Zwrot do drabiny",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Obraca ciało w stronę drabiny podczas wspinania",
    "text.bodymotion.enable.crawling": "Pełzanie",
    "text.bodymotion.enable.crawling.tooltip": "Pochyla ciało w dół podczas pełzania przez szczeliny",
    "text.bodymotion.enable.eatdrinkanimation": "Jedzenie i picie",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Przynosi trzymane jedzenie i napoje do ust",
    "text.bodymotion.enable.rowboatanimation": "Wiosłowanie",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Porusza rękami podczas wiosłowania w łodzi",
    "text.bodymotion.enable.horseanimation": "Jazda konna",
    "text.bodymotion.enable.horseanimation.tooltip": "Trzyma lejce podczas jazdy koniem",
    "text.bodymotion.enable.itemSwapAnimation": "Zamiana przedmiotu",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Odtwarza mały ruch, gdy trzymany przedmiot się zmienia",
    "text.bodymotion.enable.petAnimation": "Głaskanie zwierząt",
    "text.bodymotion.enable.petAnimation.tooltip": "Głaszcze wilka lub kota, obok którego się przykucniesz",
    "text.bodymotion.enable.freezingAnimation": "Marznięcie",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Drzy i obejmuje się ramionami podczas marznięcia",
    "text.bodymotion.enable.clampCrossbowAnimations": "Limit celowania kuszą",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Ogranicza, jak daleko obraca się ciało przy celowaniu kuszą",
    "text.bodymotion.enable.burningAnimation": "Płonięcie",
    "text.bodymotion.enable.burningAnimation.tooltip": "Macha ramionami, gdy płonie",
    "text.bodymotion.enable.animationsmoothing": "Wygładzanie animacji",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Sprawia, że ruchy rąk i nóg są płynniejsze, bez szarpnięć",
    "text.bodymotion.disableLegSmoothing": "Nogi bez wygładzania",
    "text.bodymotion.disableLegSmoothing.tooltip": "Nie wygładza ruchów nóg",
    "text.bodymotion.enable.limitRotationLockToFP": "Tylko pierwsza osoba",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Stosuje blokadę obrotu tylko z pierwszej osoby",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Blokada dla wszystkich",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Stosuje blokadę obrotu u wszystkich graczy, nie tylko u ciebie",
    "text.bodymotion.enable.rotationlocking": "Blokada obrotu ciała",
    "text.bodymotion.enable.rotationlocking.tooltip": "Utrzymuje ciało obrócone tam, gdzie patrzy głowa",
    "text.bodymotion.animateLanterns": "Kołyszące latarnie",
    "text.bodymotion.animateLanterns.tooltip": "Pozwala latarniom w dłoni się kołysać",
    "text.bodymotion.enable.holdUpOnlySelf": "Pokaz tylko twoich przedmiotów",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Do pokazu podnoszone są tylko twoje przedmioty",
    "text.bodymotion.enable.tweakElytraAnimation": "Korekty elytr",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Czyni pozę lotu w elytrze bardziej naturalną",
    "text.bodymotion.enable.dontholditemsinbed": "Bez przedmiotów w łóżku",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Chowa trzymane przedmioty podczas snu",
    "text.bodymotion.enable.freezearmsinbed": "Spokojne ręce we śnie",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Utrzymuje ręce nieruchomo podczas snu",
    "text.bodymotion.enable.offhandhiding": "Ukrycie drugiej ręki z łukiem",
    "text.bodymotion.enable.offhandhiding.tooltip": "Chowa przedmiot w drugiej ręce, gdy naciągasz łuk",
    "text.bodymotion.enable.narutoRunning": "Bieg Naruto",
    "text.bodymotion.enable.narutoRunning.tooltip": "Niesie ręce z tyłu podczas sprintu, w stylu ninja",
    "text.bodymotion.enable.huggingAnimation": "Przytulanie",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Przytula innego gracza, do którego się podkradniesz",
    "text.bodymotion.enable.fallingAnimation": "Spadanie",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Podnosi ręce podczas spadania z wysokości",
    "text.bodymotion.enable.enableHorseLegAnimation": "Pozy nóg na koniu",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Ustawia nogi w pozach podczas jazdy konnej",
    "text.bodymotion.ladderAnimationAmplifier": "Rozmach ramion na drabinie",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Jak daleko machają ramiona podczas wspinania",
    "text.bodymotion.ladderAnimationArmHeight": "Wysokość ramion na drabinie",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Jak wysoko sięgają ramiona podczas wspinania",
    "text.bodymotion.ladderAnimationArmSpeed": "Szybkość ramion na drabinie",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Jak szybko ramiona wspinają",
    "text.bodymotion.smoothingSpeed": "Siła wygładzania",
    "text.bodymotion.smoothingSpeed.tooltip": "Jak mocno wygładzane są animacje",
    "text.bodymotion.maxNormalAngle": "Zwykły kąt",
    "text.bodymotion.maxNormalAngle.tooltip": "Kąt, pod jakim ciało trzyma się w zwykłej grze",
    "text.bodymotion.maxBlockingAngle": "Kąt przy bloku",
    "text.bodymotion.maxBlockingAngle.tooltip": "Kąt, pod jakim ciało trzyma się przy bloku tarczą",
    "text.bodymotion.holdUpItemOffset": "Przesunięcie przy pokazie",
    "text.bodymotion.holdUpItemOffset.tooltip": "Podnosi lub opuszcza pokazywany przedmiot",
    "text.bodymotion.holdUpCameraOffset": "Przesunięcie od kamery",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Przybliża lub oddala pokazywany przedmiot od kamery",
    "text.bodymotion.rotationlock": "Obrót ciała",
    "text.bodymotion.rotationlock.tooltip": "Jak ciało jest blokowane względem głowy",
    "text.bodymotion.rotationlock.NONE": "Wył.",
    "text.bodymotion.rotationlock.FIXED": "Sztywno",
    "text.bodymotion.rotationlock.SMOOTH": "Płynnie",
    "text.bodymotion.holdUpItemsMode": "Tryb pokazu",
    "text.bodymotion.holdUpItemsMode.tooltip": "Które przedmioty podnoszone są do pokazu",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Tylko wybrane",
    "text.bodymotion.holdUpItemsMode.ALL": "Wszystko",
    "text.bodymotion.holdUpItemsMode.NONE": "Nic",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Wszystko oprócz wybranych",
    "text.bodymotion.holdUpTarget": "Cel pokazu",
    "text.bodymotion.holdUpTarget.tooltip": "Dokąd wskazuje podniesiony przedmiot",
    "text.bodymotion.holdUpTarget.NONE": "Nigdzie",
    "text.bodymotion.holdUpTarget.CAMERA": "Na kamerę",
    "text.bodymotion.line.animations": "Animacje",
    "text.bodymotion.line.smoothing": "Wygładzanie",
    "text.bodymotion.line.rotation": "Obrót",
    "text.bodymotion.line.rotationAngle": "Kąty pochylenia",
    "text.bodymotion.line.holdup": "Pokaz przedmiotów",
    "text.bodymotion.line.fixes": "Poprawki",
    "text.bodymotion.line.fun": "Zabawa",
    "text.bodymotion.tab.settings": "Ustawienia",
    "text.bodymotion.tab.holdup": "Pokaz przedmiotów",
    "text.bodymotion.tab.lantern": "Latarnie"
}
"##.as_bytes(),
    ),
    (
        "pt_br",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Mapas no mundo",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Mostra o mapa segurado nas mãos do jogador em terceira pessoa",
    "text.bodymotion.enable.ladderanimation": "Animação de escalada",
    "text.bodymotion.enable.ladderanimation.tooltip": "Move braços e pernas ao escalar escadas",
    "text.bodymotion.enable.rotatetoladder": "Virar para a escada",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Vira o corpo para a escada ao escalar",
    "text.bodymotion.enable.crawling": "Rastejar",
    "text.bodymotion.enable.crawling.tooltip": "Abaixa o corpo ao rastejar por vãos",
    "text.bodymotion.enable.eatdrinkanimation": "Comer e beber",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Leva a comida e as bebidas seguradas até a boca",
    "text.bodymotion.enable.rowboatanimation": "Remar no barco",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Move os braços ao remar no barco",
    "text.bodymotion.enable.horseanimation": "Andar a cavalo",
    "text.bodymotion.enable.horseanimation.tooltip": "Segura as rédeas montado no cavalo",
    "text.bodymotion.enable.itemSwapAnimation": "Troca de item",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Faz um pequeno movimento quando o item na mão muda",
    "text.bodymotion.enable.petAnimation": "Fazer carinho",
    "text.bodymotion.enable.petAnimation.tooltip": "Faz carinho num lobo ou gato ao se agachar do lado",
    "text.bodymotion.enable.freezingAnimation": "Congelamento",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Treme e abraça os braços enquanto congela",
    "text.bodymotion.enable.clampCrossbowAnimations": "Limite da mira da balestra",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Limita quanto o corpo gira ao mirar a balestra",
    "text.bodymotion.enable.burningAnimation": "Queimando",
    "text.bodymotion.enable.burningAnimation.tooltip": "Balança os braços enquanto queima",
    "text.bodymotion.enable.animationsmoothing": "Suavização de animações",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Deixa os movimentos dos braços e pernas mais suaves, sem solavancos",
    "text.bodymotion.disableLegSmoothing": "Pernas sem suavização",
    "text.bodymotion.disableLegSmoothing.tooltip": "Não suaviza os movimentos das pernas",
    "text.bodymotion.enable.limitRotationLockToFP": "Só em primeira pessoa",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Aplica a trava de rotação só em primeira pessoa",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Trava para todos",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Aplica a trava de rotação a todos os jogadores, não só a você",
    "text.bodymotion.enable.rotationlocking": "Trava de rotação do corpo",
    "text.bodymotion.enable.rotationlocking.tooltip": "Mantém o corpo virado para onde a cabeça olha",
    "text.bodymotion.animateLanterns": "Lanterna balançando",
    "text.bodymotion.animateLanterns.tooltip": "Deixa as lanternas na mão balançarem",
    "text.bodymotion.enable.holdUpOnlySelf": "Mostrar só os seus itens",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Só os seus próprios itens são levantados para mostrar",
    "text.bodymotion.enable.tweakElytraAnimation": "Ajustes da elytra",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Deixa a pose de voo com elytra mais natural",
    "text.bodymotion.enable.dontholditemsinbed": "Sem itens na cama",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Guarda os itens da mão ao dormir",
    "text.bodymotion.enable.freezearmsinbed": "Braços quietos na cama",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Mantém os braços parados ao dormir",
    "text.bodymotion.enable.offhandhiding": "Esconder a outra mão com o arco",
    "text.bodymotion.enable.offhandhiding.tooltip": "Esconde o item da mão secundária ao puxar o arco",
    "text.bodymotion.enable.narutoRunning": "Corrida Naruto",
    "text.bodymotion.enable.narutoRunning.tooltip": "Deixa os braços para trás ao correr, estilo ninja",
    "text.bodymotion.enable.huggingAnimation": "Abraçar",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Abraça outro jogador que você chega agachado",
    "text.bodymotion.enable.fallingAnimation": "Caindo",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Levanta os braços ao cair de alto",
    "text.bodymotion.enable.enableHorseLegAnimation": "Poses das pernas no cavalo",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Põe as pernas em pose montado no cavalo",
    "text.bodymotion.ladderAnimationAmplifier": "Amplitude dos braços na escada",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "O quanto os braços balançam ao escalar",
    "text.bodymotion.ladderAnimationArmHeight": "Altura dos braços na escada",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "O quanto os braços sobem ao escalar",
    "text.bodymotion.ladderAnimationArmSpeed": "Velocidade dos braços na escada",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "A rapidez dos braços ao escalar",
    "text.bodymotion.smoothingSpeed": "Força da suavização",
    "text.bodymotion.smoothingSpeed.tooltip": "O quanto as animações são suavizadas",
    "text.bodymotion.maxNormalAngle": "Ângulo normal",
    "text.bodymotion.maxNormalAngle.tooltip": "O ângulo do corpo em relação à cabeça no jogo normal",
    "text.bodymotion.maxBlockingAngle": "Ângulo ao bloquear",
    "text.bodymotion.maxBlockingAngle.tooltip": "O ângulo do corpo ao bloquear com o escudo",
    "text.bodymotion.holdUpItemOffset": "Deslocamento do item mostrado",
    "text.bodymotion.holdUpItemOffset.tooltip": "Sobe ou desce o item levantado",
    "text.bodymotion.holdUpCameraOffset": "Deslocamento da câmera",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Aproxima ou afasta o item levantado da câmera",
    "text.bodymotion.rotationlock": "Rotação do corpo",
    "text.bodymotion.rotationlock.tooltip": "Como o corpo é travado em relação à cabeça",
    "text.bodymotion.rotationlock.NONE": "Desligado",
    "text.bodymotion.rotationlock.FIXED": "Fixo",
    "text.bodymotion.rotationlock.SMOOTH": "Suave",
    "text.bodymotion.holdUpItemsMode": "Modo de exibição",
    "text.bodymotion.holdUpItemsMode.tooltip": "Quais itens são levantados para mostrar",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Só os escolhidos",
    "text.bodymotion.holdUpItemsMode.ALL": "Tudo",
    "text.bodymotion.holdUpItemsMode.NONE": "Nada",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Tudo menos os escolhidos",
    "text.bodymotion.holdUpTarget": "Alvo da exibição",
    "text.bodymotion.holdUpTarget.tooltip": "Para onde o item levantado aponta",
    "text.bodymotion.holdUpTarget.NONE": "Nada",
    "text.bodymotion.holdUpTarget.CAMERA": "Câmera",
    "text.bodymotion.line.animations": "Animações",
    "text.bodymotion.line.smoothing": "Suavização",
    "text.bodymotion.line.rotation": "Rotação",
    "text.bodymotion.line.rotationAngle": "Ângulos do corpo",
    "text.bodymotion.line.holdup": "Itens exibidos",
    "text.bodymotion.line.fixes": "Correções",
    "text.bodymotion.line.fun": "Diversão",
    "text.bodymotion.tab.settings": "Ajustes",
    "text.bodymotion.tab.holdup": "Itens exibidos",
    "text.bodymotion.tab.lantern": "Lanternas"
}
"##.as_bytes(),
    ),
    (
        "pt_pt",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Mapas no mundo",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Mostra o mapa nas mãos do jogador em terceira pessoa",
    "text.bodymotion.enable.ladderanimation": "Animação ao trepar",
    "text.bodymotion.enable.ladderanimation.tooltip": "Move os braços e as pernas ao trepar escadas",
    "text.bodymotion.enable.rotatetoladder": "Virar para a escada",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Vira o corpo para a escada ao trepar",
    "text.bodymotion.enable.crawling": "Rastejar",
    "text.bodymotion.enable.crawling.tooltip": "Baixa o corpo ao rastejar por vãos",
    "text.bodymotion.enable.eatdrinkanimation": "Comer e beber",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Leva a comida e as bebidas na mão até à boca",
    "text.bodymotion.enable.rowboatanimation": "Remar no barco",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Move os braços ao remar no barco",
    "text.bodymotion.enable.horseanimation": "Andar a cavalo",
    "text.bodymotion.enable.horseanimation.tooltip": "Segura as rédeas montado no cavalo",
    "text.bodymotion.enable.itemSwapAnimation": "Troca de item",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Faz um pequeno movimento quando o item na mão muda",
    "text.bodymotion.enable.petAnimation": "Fazer miminhos",
    "text.bodymotion.enable.petAnimation.tooltip": "Faz miminhos a um lobo ou gato quando te agachas ao lado",
    "text.bodymotion.enable.freezingAnimation": "Congelar",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Estremece e abraça os braços enquanto congela",
    "text.bodymotion.enable.clampCrossbowAnimations": "Limite da mira da besta",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Limita quanto o corpo roda ao mirar a besta",
    "text.bodymotion.enable.burningAnimation": "A arder",
    "text.bodymotion.enable.burningAnimation.tooltip": "Abana os braços enquanto arde",
    "text.bodymotion.enable.animationsmoothing": "Suavização das animações",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Torna os movimentos dos braços e das pernas mais suaves, sem soluços",
    "text.bodymotion.disableLegSmoothing": "Pernas sem suavização",
    "text.bodymotion.disableLegSmoothing.tooltip": "Não suaviza os movimentos das pernas",
    "text.bodymotion.enable.limitRotationLockToFP": "Só em primeira pessoa",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Aplica o bloqueio de rotação só em primeira pessoa",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Bloqueio para todos",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Aplica o bloqueio de rotação a todos os jogadores, não só a ti",
    "text.bodymotion.enable.rotationlocking": "Bloqueio de rotação do corpo",
    "text.bodymotion.enable.rotationlocking.tooltip": "Mantém o corpo virado para onde a cabeça olha",
    "text.bodymotion.animateLanterns": "Lanterna a abanar",
    "text.bodymotion.animateLanterns.tooltip": "Deixa as lanternas na mão abanar",
    "text.bodymotion.enable.holdUpOnlySelf": "Mostrar só os teus itens",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Só os teus próprios itens são levantados para mostrar",
    "text.bodymotion.enable.tweakElytraAnimation": "Ajustes da elytra",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Torna a pose de voo com elytra mais natural",
    "text.bodymotion.enable.dontholditemsinbed": "Sem itens na cama",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Guarda os itens nas mãos ao dormir",
    "text.bodymotion.enable.freezearmsinbed": "Braços parados na cama",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Mantém os braços imóveis ao dormir",
    "text.bodymotion.enable.offhandhiding": "Esconder a outra mão com o arco",
    "text.bodymotion.enable.offhandhiding.tooltip": "Esconde o item da outra mão ao puxar o arco",
    "text.bodymotion.enable.narutoRunning": "Corrida Naruto",
    "text.bodymotion.enable.narutoRunning.tooltip": "Deixa os braços atrás ao correr, estilo ninja",
    "text.bodymotion.enable.huggingAnimation": "Abraçar",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Abraça outro jogador a quem te chegas agachado",
    "text.bodymotion.enable.fallingAnimation": "A cair",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Levanta os braços ao cair de alto",
    "text.bodymotion.enable.enableHorseLegAnimation": "Poses das pernas no cavalo",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Põe as pernas em pose montado no cavalo",
    "text.bodymotion.ladderAnimationAmplifier": "Amplitude dos braços na escada",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "O quanto os braços abanam ao trepar",
    "text.bodymotion.ladderAnimationArmHeight": "Altura dos braços na escada",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "O quanto os braços sobem ao trepar",
    "text.bodymotion.ladderAnimationArmSpeed": "Velocidade dos braços na escada",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "A rapidez dos braços ao trepar",
    "text.bodymotion.smoothingSpeed": "Força da suavização",
    "text.bodymotion.smoothingSpeed.tooltip": "O quanto as animações são suavizadas",
    "text.bodymotion.maxNormalAngle": "Ângulo normal",
    "text.bodymotion.maxNormalAngle.tooltip": "O ângulo do corpo em relação à cabeça em jogo normal",
    "text.bodymotion.maxBlockingAngle": "Ângulo ao bloquear",
    "text.bodymotion.maxBlockingAngle.tooltip": "O ângulo do corpo ao bloquear com o escudo",
    "text.bodymotion.holdUpItemOffset": "Deslocamento do item mostrado",
    "text.bodymotion.holdUpItemOffset.tooltip": "Sobe ou desce o item levantado",
    "text.bodymotion.holdUpCameraOffset": "Deslocamento da câmara",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Aproxima ou afasta o item levantado da câmara",
    "text.bodymotion.rotationlock": "Rotação do corpo",
    "text.bodymotion.rotationlock.tooltip": "Como o corpo é bloqueado em relação à cabeça",
    "text.bodymotion.rotationlock.NONE": "Desligado",
    "text.bodymotion.rotationlock.FIXED": "Fixo",
    "text.bodymotion.rotationlock.SMOOTH": "Suave",
    "text.bodymotion.holdUpItemsMode": "Modo de exibição",
    "text.bodymotion.holdUpItemsMode.tooltip": "Que itens são levantados para mostrar",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Só os escolhidos",
    "text.bodymotion.holdUpItemsMode.ALL": "Tudo",
    "text.bodymotion.holdUpItemsMode.NONE": "Nada",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Tudo menos os escolhidos",
    "text.bodymotion.holdUpTarget": "Alvo da exibição",
    "text.bodymotion.holdUpTarget.tooltip": "Para onde o item levantado aponta",
    "text.bodymotion.holdUpTarget.NONE": "Nada",
    "text.bodymotion.holdUpTarget.CAMERA": "Câmara",
    "text.bodymotion.line.animations": "Animações",
    "text.bodymotion.line.smoothing": "Suavização",
    "text.bodymotion.line.rotation": "Rotação",
    "text.bodymotion.line.rotationAngle": "Ângulos do corpo",
    "text.bodymotion.line.holdup": "Itens exibidos",
    "text.bodymotion.line.fixes": "Correções",
    "text.bodymotion.line.fun": "Diversão",
    "text.bodymotion.tab.settings": "Definições",
    "text.bodymotion.tab.holdup": "Itens exibidos",
    "text.bodymotion.tab.lantern": "Lanternas"
}
"##.as_bytes(),
    ),
    (
        "ru_ru",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Карты в мире",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Показывает карту в руках игрока от третьего лица",
    "text.bodymotion.enable.ladderanimation": "Анимация лазания",
    "text.bodymotion.enable.ladderanimation.tooltip": "Двигает руками и ногами при лазании по лестницам",
    "text.bodymotion.enable.rotatetoladder": "Поворот к лестнице",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Разворачивает тело к лестнице при лазании",
    "text.bodymotion.enable.crawling": "Ползание",
    "text.bodymotion.enable.crawling.tooltip": "Наклоняет тело вниз при ползании в щели",
    "text.bodymotion.enable.eatdrinkanimation": "Еда и напитки",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Подносит еду и напитки в руке ко рту",
    "text.bodymotion.enable.rowboatanimation": "Гребля в лодке",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Двигает руками при гребле в лодке",
    "text.bodymotion.enable.horseanimation": "Верховая езда",
    "text.bodymotion.enable.horseanimation.tooltip": "Держит поводья, сидя на лошади",
    "text.bodymotion.enable.itemSwapAnimation": "Смена предмета",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Проигрывает небольшое движение, когда предмет в руке меняется",
    "text.bodymotion.enable.petAnimation": "Поглаживание",
    "text.bodymotion.enable.petAnimation.tooltip": "Гладит волка или кошку, рядом с которыми вы присели",
    "text.bodymotion.enable.freezingAnimation": "Обмерзание",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Дрожит и обхватывает себя руками при обмерзании",
    "text.bodymotion.enable.clampCrossbowAnimations": "Ограничение прицеливания",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Ограничивает, насколько тело поворачивается при прицеливании из арбалета",
    "text.bodymotion.enable.burningAnimation": "Горение",
    "text.bodymotion.enable.burningAnimation.tooltip": "Машет руками, пока горит",
    "text.bodymotion.enable.animationsmoothing": "Сглаживание анимаций",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Делает движения рук и ног плавнее, без резких скачков",
    "text.bodymotion.disableLegSmoothing": "Без сглаживания ног",
    "text.bodymotion.disableLegSmoothing.tooltip": "Не сглаживает движения ног",
    "text.bodymotion.enable.limitRotationLockToFP": "Только от первого лица",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Применяет фиксацию поворота только от первого лица",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Фиксация поворота для всех",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Применяет фиксацию поворота ко всем игрокам, а не только к вам",
    "text.bodymotion.enable.rotationlocking": "Фиксация поворота тела",
    "text.bodymotion.enable.rotationlocking.tooltip": "Держит тело повёрнутым туда, куда смотрит голова",
    "text.bodymotion.animateLanterns": "Качающиеся фонари",
    "text.bodymotion.animateLanterns.tooltip": "Даёт фонарям в руке покачиваться",
    "text.bodymotion.enable.holdUpOnlySelf": "Показ только ваших предметов",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Для показа поднимаются только ваши предметы",
    "text.bodymotion.enable.tweakElytraAnimation": "Правки элитр",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Делает позу полёта на элитрах естественнее",
    "text.bodymotion.enable.dontholditemsinbed": "Без предметов в кровати",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Убирает предметы из рук во время сна",
    "text.bodymotion.enable.freezearmsinbed": "Спокойные руки во сне",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Держит руки неподвижными во время сна",
    "text.bodymotion.enable.offhandhiding": "Скрытие второй руки с луком",
    "text.bodymotion.enable.offhandhiding.tooltip": "Скрывает предмет во второй руке, когда вы натягиваете лук",
    "text.bodymotion.enable.narutoRunning": "Бег Наруто",
    "text.bodymotion.enable.narutoRunning.tooltip": "Несёт руки позади при беге, в стиле ниндзя",
    "text.bodymotion.enable.huggingAnimation": "Объятия",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Обнимает другого игрока, к которому подкрались",
    "text.bodymotion.enable.fallingAnimation": "Падение",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Поднимает руки при падении с высоты",
    "text.bodymotion.enable.enableHorseLegAnimation": "Позы ног на лошади",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Позирует ноги при верховой езде",
    "text.bodymotion.ladderAnimationAmplifier": "Размах рук на лестнице",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Насколько широко руки машут при лазании",
    "text.bodymotion.ladderAnimationArmHeight": "Высота рук на лестнице",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Насколько высоко тянутся руки при лазании",
    "text.bodymotion.ladderAnimationArmSpeed": "Скорость рук на лестнице",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Как быстро руки лазают",
    "text.bodymotion.smoothingSpeed": "Сила сглаживания",
    "text.bodymotion.smoothingSpeed.tooltip": "Насколько сильно сглаживаются анимации",
    "text.bodymotion.maxNormalAngle": "Обычный угол",
    "text.bodymotion.maxNormalAngle.tooltip": "Угол, под которым тело держится в обычной игре",
    "text.bodymotion.maxBlockingAngle": "Угол при блоке",
    "text.bodymotion.maxBlockingAngle.tooltip": "Угол, под которым тело держится при блоке щитом",
    "text.bodymotion.holdUpItemOffset": "Смещение при показе",
    "text.bodymotion.holdUpItemOffset.tooltip": "Поднимает или опускает показываемый предмет",
    "text.bodymotion.holdUpCameraOffset": "Смещение от камеры",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Двигает показываемый предмет ближе к камере или дальше",
    "text.bodymotion.rotationlock": "Поворот тела",
    "text.bodymotion.rotationlock.tooltip": "Как тело фиксируется относительно головы",
    "text.bodymotion.rotationlock.NONE": "Выкл.",
    "text.bodymotion.rotationlock.FIXED": "Фиксированный",
    "text.bodymotion.rotationlock.SMOOTH": "Плавный",
    "text.bodymotion.holdUpItemsMode": "Режим показа",
    "text.bodymotion.holdUpItemsMode.tooltip": "Какие предметы поднимаются для показа",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Только выбранные",
    "text.bodymotion.holdUpItemsMode.ALL": "Всё",
    "text.bodymotion.holdUpItemsMode.NONE": "Ничего",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Всё, кроме выбранных",
    "text.bodymotion.holdUpTarget": "Цель показа",
    "text.bodymotion.holdUpTarget.tooltip": "Куда направлен поднятый предмет",
    "text.bodymotion.holdUpTarget.NONE": "Никуда",
    "text.bodymotion.holdUpTarget.CAMERA": "На камеру",
    "text.bodymotion.line.animations": "Анимации",
    "text.bodymotion.line.smoothing": "Сглаживание",
    "text.bodymotion.line.rotation": "Поворот",
    "text.bodymotion.line.rotationAngle": "Углы наклона",
    "text.bodymotion.line.holdup": "Показ предметов",
    "text.bodymotion.line.fixes": "Исправления",
    "text.bodymotion.line.fun": "Развлечения",
    "text.bodymotion.tab.settings": "Настройки",
    "text.bodymotion.tab.holdup": "Показ предметов",
    "text.bodymotion.tab.lantern": "Фонари"
}
"##.as_bytes(),
    ),
    (
        "sv_se",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Kartor i världen",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Visar en hållen karta på spelarens händer i tredjeperson",
    "text.bodymotion.enable.ladderanimation": "Klätteranimation",
    "text.bodymotion.enable.ladderanimation.tooltip": "Rör på armar och ben vid klättring på stegar",
    "text.bodymotion.enable.rotatetoladder": "Vänd mot stegen",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Vänder kroppen mot stegen vid klättring",
    "text.bodymotion.enable.crawling": "Kräla",
    "text.bodymotion.enable.crawling.tooltip": "Lutar kroppen nedåt vid krälande genom springor",
    "text.bodymotion.enable.eatdrinkanimation": "Äta och dricka",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "För hållen mat och dryck till munnen",
    "text.bodymotion.enable.rowboatanimation": "Rodda",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Rör på armarna när man roddar en båt",
    "text.bodymotion.enable.horseanimation": "Hästridning",
    "text.bodymotion.enable.horseanimation.tooltip": "Håller tömmarna när man rider en häst",
    "text.bodymotion.enable.itemSwapAnimation": "Byte av föremål",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Spelar en liten rörelse när föremålet i handen byts",
    "text.bodymotion.enable.petAnimation": "Gosa med djur",
    "text.bodymotion.enable.petAnimation.tooltip": "Gosar med en varg eller katt man hukar bredvid",
    "text.bodymotion.enable.freezingAnimation": "Frysning",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Darrar och kramar armarna när man fryser",
    "text.bodymotion.enable.clampCrossbowAnimations": "Armborst-siktbegränsning",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Begränsar hur mycket kroppen vrider sig när man siktar med armborst",
    "text.bodymotion.enable.burningAnimation": "Brinner",
    "text.bodymotion.enable.burningAnimation.tooltip": "Viftar med armarna medan man brinner",
    "text.bodymotion.enable.animationsmoothing": "Mjukare animationer",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Gör arm- och benrörelser mjukare, utan ryck",
    "text.bodymotion.disableLegSmoothing": "Ingen mjukning för benen",
    "text.bodymotion.disableLegSmoothing.tooltip": "Mjukar inte benens rörelser",
    "text.bodymotion.enable.limitRotationLockToFP": "Endast första person",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Tillämpar rotationslåset bara i första person",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Lås för alla",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Tillämpar rotationslåset på alla spelare, inte bara du",
    "text.bodymotion.enable.rotationlocking": "Rotationslås för kroppen",
    "text.bodymotion.enable.rotationlocking.tooltip": "Håller kroppen vänd dit huvudet tittar",
    "text.bodymotion.animateLanterns": "Svängande lyktor",
    "text.bodymotion.animateLanterns.tooltip": "Låter lyktor i handen gunga",
    "text.bodymotion.enable.holdUpOnlySelf": "Visa bara dina föremål",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Bara dina egna föremål hålls upp för att visas",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytra-fixar",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Gör flygposer med elytra mer naturliga",
    "text.bodymotion.enable.dontholditemsinbed": "Inga föremål i sängen",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Lägger undan föremål i händerna när man sover",
    "text.bodymotion.enable.freezearmsinbed": "Stillhållna armar i säng",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Håller armarna stilla när man sover",
    "text.bodymotion.enable.offhandhiding": "Dölj andra handen vid båge",
    "text.bodymotion.enable.offhandhiding.tooltip": "Döljer föremålet i andra handen när du spänner en båge",
    "text.bodymotion.enable.narutoRunning": "Naruto-lopp",
    "text.bodymotion.enable.narutoRunning.tooltip": "Låter armarna släpa efter i sprint, ninjastil",
    "text.bodymotion.enable.huggingAnimation": "Kramar",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Kramar en annan spelare du smyger dig fram till",
    "text.bodymotion.enable.fallingAnimation": "Fall",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Hissar armarna när man faller från höjden",
    "text.bodymotion.enable.enableHorseLegAnimation": "Hästbensposer",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Poserar benen när man rider",
    "text.bodymotion.ladderAnimationAmplifier": "Armutslag vid klättring",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Hur mycket armarna svingar vid klättring",
    "text.bodymotion.ladderAnimationArmHeight": "Armhöjd vid klättring",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Hur högt armarna räcker vid klättring",
    "text.bodymotion.ladderAnimationArmSpeed": "Armhastighet vid klättring",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Hur snabbt armarna klättrar",
    "text.bodymotion.smoothingSpeed": "Mjukningsstyrka",
    "text.bodymotion.smoothingSpeed.tooltip": "Hur mycket animationerna mjukas",
    "text.bodymotion.maxNormalAngle": "Normal kroppsvinkel",
    "text.bodymotion.maxNormalAngle.tooltip": "Vinkeln kroppen håller mot huvudet i vanligt spel",
    "text.bodymotion.maxBlockingAngle": "Kroppsvinkel vid block",
    "text.bodymotion.maxBlockingAngle.tooltip": "Vinkeln kroppen håller vid block med sköld",
    "text.bodymotion.holdUpItemOffset": "Visningsförskjutning",
    "text.bodymotion.holdUpItemOffset.tooltip": "Höjer eller sänker det uppvisade föremålet",
    "text.bodymotion.holdUpCameraOffset": "Kameraförskjutning",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Flyttar det uppvisade föremålet närmare eller längre från kameran",
    "text.bodymotion.rotationlock": "Kroppsrotation",
    "text.bodymotion.rotationlock.tooltip": "Hur kroppen låses till huvudet",
    "text.bodymotion.rotationlock.NONE": "Av",
    "text.bodymotion.rotationlock.FIXED": "Fast",
    "text.bodymotion.rotationlock.SMOOTH": "Mjuk",
    "text.bodymotion.holdUpItemsMode": "Visningsläge",
    "text.bodymotion.holdUpItemsMode.tooltip": "Vilka föremål hålls upp för att visas",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Bara valda",
    "text.bodymotion.holdUpItemsMode.ALL": "Allt",
    "text.bodymotion.holdUpItemsMode.NONE": "Inget",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Allt utom de valda",
    "text.bodymotion.holdUpTarget": "Visningsmål",
    "text.bodymotion.holdUpTarget.tooltip": "Vart det uppvisade föremålet pekar",
    "text.bodymotion.holdUpTarget.NONE": "Ingenstans",
    "text.bodymotion.holdUpTarget.CAMERA": "Kameran",
    "text.bodymotion.line.animations": "Animationer",
    "text.bodymotion.line.smoothing": "Mjukning",
    "text.bodymotion.line.rotation": "Rotation",
    "text.bodymotion.line.rotationAngle": "Kroppsvinklar",
    "text.bodymotion.line.holdup": "Visade föremål",
    "text.bodymotion.line.fixes": "Fixar",
    "text.bodymotion.line.fun": "Kul",
    "text.bodymotion.tab.settings": "Inställningar",
    "text.bodymotion.tab.holdup": "Visade föremål",
    "text.bodymotion.tab.lantern": "Lyktor"
}
"##.as_bytes(),
    ),
    (
        "tr_tr",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Dünyada haritalar",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Eldeki haritayı oyuncunun ellerinde üçüncü şahısta gösterir",
    "text.bodymotion.enable.ladderanimation": "Tırmanma animasyonu",
    "text.bodymotion.enable.ladderanimation.tooltip": "Merdiven tırmanırken kolları ve bacakları oynatır",
    "text.bodymotion.enable.rotatetoladder": "Merdivene dön",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Tırmanırken gövdeyi merdivene çevirir",
    "text.bodymotion.enable.crawling": "Sürünme",
    "text.bodymotion.enable.crawling.tooltip": "Boşluklardan sürünürken gövdeyi aşağı eğer",
    "text.bodymotion.enable.eatdrinkanimation": "Yeme ve içme",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Eldeki yemek ve içecekleri ağza götürür",
    "text.bodymotion.enable.rowboatanimation": "Kürek çekme",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Tekne kürek çekerken kolları oynatır",
    "text.bodymotion.enable.horseanimation": "Ata binme",
    "text.bodymotion.enable.horseanimation.tooltip": "Ata binerken dizginleri tutar",
    "text.bodymotion.enable.itemSwapAnimation": "Eşya değişimi",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Eldeki eşya değişince küçük bir hareket oynatır",
    "text.bodymotion.enable.petAnimation": "Hayvan sevme",
    "text.bodymotion.enable.petAnimation.tooltip": "Yanına çömelince bir kurdu ya da kediyi sever",
    "text.bodymotion.enable.freezingAnimation": "Donma",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Donarken titrer ve kollarını sarar",
    "text.bodymotion.enable.clampCrossbowAnimations": "Tatar yayı nişan sınırı",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Tatar yayıyla nişan alırken gövdenin dönmesini sınırlar",
    "text.bodymotion.enable.burningAnimation": "Yanma",
    "text.bodymotion.enable.burningAnimation.tooltip": "Yanarken kolları sallar",
    "text.bodymotion.enable.animationsmoothing": "Animasyon yumuşatma",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Kol ve bacak hareketlerini yumuşatır, sarsıntısız",
    "text.bodymotion.disableLegSmoothing": "Bacakları yumuşatma",
    "text.bodymotion.disableLegSmoothing.tooltip": "Bacak hareketlerini yumuşatmaz",
    "text.bodymotion.enable.limitRotationLockToFP": "Sadece birinci şahıs",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Dönme kilidini sadece birinci şahısta uygular",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Kilit herkese",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Dönme kilidini yalnız sana değil, tüm oyunculara uygular",
    "text.bodymotion.enable.rotationlocking": "Gövde dönme kilidi",
    "text.bodymotion.enable.rotationlocking.tooltip": "Gövdeyi başın baktığı yöne çevrilmiş tutar",
    "text.bodymotion.animateLanterns": "Sallanan fenerler",
    "text.bodymotion.animateLanterns.tooltip": "Elindeki fenerlerin sallanmasını sağlar",
    "text.bodymotion.enable.holdUpOnlySelf": "Sadece kendi eşyanı göster",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Yalnızca senin kendi eşyaların gösterilmek için kaldırılır",
    "text.bodymotion.enable.tweakElytraAnimation": "Elytra düzeltmeleri",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Elytrayla uçuş pozunu daha doğal yapar",
    "text.bodymotion.enable.dontholditemsinbed": "Yatakta eşya yok",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Uyurken eldeki eşyaları kaldırır",
    "text.bodymotion.enable.freezearmsinbed": "Yatakta durgun kollar",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Uyurken kolları sabit tutar",
    "text.bodymotion.enable.offhandhiding": "Yay çekerken diğer eli gizle",
    "text.bodymotion.enable.offhandhiding.tooltip": "Yay çekerken diğer elindeki eşyayı gizler",
    "text.bodymotion.enable.narutoRunning": "Naruto koşusu",
    "text.bodymotion.enable.narutoRunning.tooltip": "Sprint sırasında kolları arkada bırakır, ninja usulü",
    "text.bodymotion.enable.huggingAnimation": "Sarılma",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Süzülerek yaklaştığın başka bir oyuncuya sarılır",
    "text.bodymotion.enable.fallingAnimation": "Düşme",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Yüksekten düşerken kolları kaldırır",
    "text.bodymotion.enable.enableHorseLegAnimation": "At bacak pozları",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Binerken bacakları pozlar",
    "text.bodymotion.ladderAnimationAmplifier": "Tırmanışta kol salınımı",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Tırmanırken kolların ne kadar salındığı",
    "text.bodymotion.ladderAnimationArmHeight": "Tırmanışta kol yüksekliği",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Tırmanırken kolların ne kadar yukarı uzandığı",
    "text.bodymotion.ladderAnimationArmSpeed": "Tırmanışta kol hızı",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Tırmanırken kolların hızı",
    "text.bodymotion.smoothingSpeed": "Yumuşatma gücü",
    "text.bodymotion.smoothingSpeed.tooltip": "Animasyonların ne kadar yumuşatıldığı",
    "text.bodymotion.maxNormalAngle": "Normal gövde açısı",
    "text.bodymotion.maxNormalAngle.tooltip": "Normal oyunda gövdenin başa göre açısı",
    "text.bodymotion.maxBlockingAngle": "Bloktaki gövde açısı",
    "text.bodymotion.maxBlockingAngle.tooltip": "Kalkanla blok yaparken gövdenin açısı",
    "text.bodymotion.holdUpItemOffset": "Gösteri eşya kaydırması",
    "text.bodymotion.holdUpItemOffset.tooltip": "Kaldırılan eşyayı yukarı ya da aşağı kaydırır",
    "text.bodymotion.holdUpCameraOffset": "Kamera kaydırması",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Kaldırılan eşyayı kameraya yaklaştırır ya da uzaklaştırır",
    "text.bodymotion.rotationlock": "Gövde dönüşü",
    "text.bodymotion.rotationlock.tooltip": "Gövdenin başa göre nasıl kilitlendiği",
    "text.bodymotion.rotationlock.NONE": "Kapalı",
    "text.bodymotion.rotationlock.FIXED": "Sabit",
    "text.bodymotion.rotationlock.SMOOTH": "Yumuşak",
    "text.bodymotion.holdUpItemsMode": "Gösteri modu",
    "text.bodymotion.holdUpItemsMode.tooltip": "Hangi eşyaların gösterilmek için kaldırıldığı",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Sadece seçililer",
    "text.bodymotion.holdUpItemsMode.ALL": "Her şey",
    "text.bodymotion.holdUpItemsMode.NONE": "Hiçbir şey",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Seçililer dışında her şey",
    "text.bodymotion.holdUpTarget": "Gösteri hedefi",
    "text.bodymotion.holdUpTarget.tooltip": "Kaldırılan eşyanın nereye baktığı",
    "text.bodymotion.holdUpTarget.NONE": "Hiçbiri",
    "text.bodymotion.holdUpTarget.CAMERA": "Kamera",
    "text.bodymotion.line.animations": "Animasyonlar",
    "text.bodymotion.line.smoothing": "Yumuşatma",
    "text.bodymotion.line.rotation": "Dönme",
    "text.bodymotion.line.rotationAngle": "Gövde açıları",
    "text.bodymotion.line.holdup": "Gösteri eşyaları",
    "text.bodymotion.line.fixes": "Düzeltmeler",
    "text.bodymotion.line.fun": "Eğlence",
    "text.bodymotion.tab.settings": "Ayarlar",
    "text.bodymotion.tab.holdup": "Gösteri eşyaları",
    "text.bodymotion.tab.lantern": "Fenerler"
}
"##.as_bytes(),
    ),
    (
        "uk_ua",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "Карти у світі",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "Показує триману карту на руках гравця від третьої особи",
    "text.bodymotion.enable.ladderanimation": "Анімація лазіння",
    "text.bodymotion.enable.ladderanimation.tooltip": "Рухає руками й ногами під час лазіння драбиною",
    "text.bodymotion.enable.rotatetoladder": "Поворот до драбини",
    "text.bodymotion.enable.rotatetoladder.tooltip": "Повертає тіло до драбини під час лазіння",
    "text.bodymotion.enable.crawling": "Повзання",
    "text.bodymotion.enable.crawling.tooltip": "Нахиляє тіло вниз під час повзання у щілини",
    "text.bodymotion.enable.eatdrinkanimation": "Їжа та напої",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "Підносить триману їжу й напої до рота",
    "text.bodymotion.enable.rowboatanimation": "Веслування",
    "text.bodymotion.enable.rowboatanimation.tooltip": "Рухає руками під час веслування у човні",
    "text.bodymotion.enable.horseanimation": "Верхова їзда",
    "text.bodymotion.enable.horseanimation.tooltip": "Тримає повід, сидячи на коні",
    "text.bodymotion.enable.itemSwapAnimation": "Заміна предмета",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "Відтворює невеликий рух, коли предмет у руці змінюється",
    "text.bodymotion.enable.petAnimation": "Погладжування тварин",
    "text.bodymotion.enable.petAnimation.tooltip": "Гладить вовка чи кота, поруч із якими ви присіли",
    "text.bodymotion.enable.freezingAnimation": "Обмерзання",
    "text.bodymotion.enable.freezingAnimation.tooltip": "Тремтить і обіймає себе руками під час обмерзання",
    "text.bodymotion.enable.clampCrossbowAnimations": "Обмеження прицілювання",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Обмежує, наскільки тіло повертається під час прицілювання з арбалета",
    "text.bodymotion.enable.burningAnimation": "Горіння",
    "text.bodymotion.enable.burningAnimation.tooltip": "Махає руками, поки горить",
    "text.bodymotion.enable.animationsmoothing": "Згладжування анімацій",
    "text.bodymotion.enable.animationsmoothing.tooltip": "Робить рухи рук і ніг плавнішими, без різких стрибків",
    "text.bodymotion.disableLegSmoothing": "Без згладжування ніг",
    "text.bodymotion.disableLegSmoothing.tooltip": "Не згладжує рухи ніг",
    "text.bodymotion.enable.limitRotationLockToFP": "Лише від першої особи",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Застосовує фіксацію повороту лише від першої особи",
    "text.bodymotion.enable.applyRotationLockToEveryone": "Фіксація повороту для всіх",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Застосовує фіксацію повороту до всіх гравців, а не лише до вас",
    "text.bodymotion.enable.rotationlocking": "Фіксація повороту тіла",
    "text.bodymotion.enable.rotationlocking.tooltip": "Утримує тіло повернутим туди, куди дивиться голова",
    "text.bodymotion.animateLanterns": "Хиткі ліхтарі",
    "text.bodymotion.animateLanterns.tooltip": "Дає ліхтарям у руці гойдатися",
    "text.bodymotion.enable.holdUpOnlySelf": "Показ лише ваших предметів",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Для показу підіймаються лише ваші предмети",
    "text.bodymotion.enable.tweakElytraAnimation": "Правки елітр",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Робить позу польоту на елітрах природнішою",
    "text.bodymotion.enable.dontholditemsinbed": "Без предметів у ліжку",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "Прибирає предмети з рук під час сну",
    "text.bodymotion.enable.freezearmsinbed": "Спокійні руки уві сні",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "Утримує руки нерухомими під час сну",
    "text.bodymotion.enable.offhandhiding": "Схов другої руки з луком",
    "text.bodymotion.enable.offhandhiding.tooltip": "Ховає предмет у другій руці, коли ви натягуєте лук",
    "text.bodymotion.enable.narutoRunning": "Біг у стилі Наруто",
    "text.bodymotion.enable.narutoRunning.tooltip": "Несе руки позаду під час бігу, у стилі ніндзя",
    "text.bodymotion.enable.huggingAnimation": "Обійми",
    "text.bodymotion.enable.huggingAnimation.tooltip": "Обіймає іншого гравця, до якого підкралися",
    "text.bodymotion.enable.fallingAnimation": "Падіння",
    "text.bodymotion.enable.fallingAnimation.tooltip": "Підіймає руки під час падіння з висоти",
    "text.bodymotion.enable.enableHorseLegAnimation": "Пози ніг на коні",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Позує ноги під час верхової їзди",
    "text.bodymotion.ladderAnimationAmplifier": "Розмах рук на драбині",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "Наскільки широко руки махають під час лазіння",
    "text.bodymotion.ladderAnimationArmHeight": "Висота рук на драбині",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "Наскільки високо тягнуться руки під час лазіння",
    "text.bodymotion.ladderAnimationArmSpeed": "Швидкість рук на драбині",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Як швидко руки лазять",
    "text.bodymotion.smoothingSpeed": "Сила згладжування",
    "text.bodymotion.smoothingSpeed.tooltip": "Наскільки сильно згладжуються анімації",
    "text.bodymotion.maxNormalAngle": "Звичайний кут",
    "text.bodymotion.maxNormalAngle.tooltip": "Кут, під яким тіло тримається у звичайній грі",
    "text.bodymotion.maxBlockingAngle": "Кут при блоку",
    "text.bodymotion.maxBlockingAngle.tooltip": "Кут, під яким тіло тримається під час блоку щитом",
    "text.bodymotion.holdUpItemOffset": "Зсув при показі",
    "text.bodymotion.holdUpItemOffset.tooltip": "Підіймає або опускає предмет, що показується",
    "text.bodymotion.holdUpCameraOffset": "Зсув від камери",
    "text.bodymotion.holdUpCameraOffset.tooltip": "Рухає предмет, що показується, ближче до камери або далі",
    "text.bodymotion.rotationlock": "Поворот тіла",
    "text.bodymotion.rotationlock.tooltip": "Як тіло фіксується відносно голови",
    "text.bodymotion.rotationlock.NONE": "Вимк.",
    "text.bodymotion.rotationlock.FIXED": "Фіксовано",
    "text.bodymotion.rotationlock.SMOOTH": "Плавно",
    "text.bodymotion.holdUpItemsMode": "Режим показу",
    "text.bodymotion.holdUpItemsMode.tooltip": "Які предмети підіймаються для показу",
    "text.bodymotion.holdUpItemsMode.CONFIG": "Лише обрані",
    "text.bodymotion.holdUpItemsMode.ALL": "Усе",
    "text.bodymotion.holdUpItemsMode.NONE": "Ніщо",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Усе, крім обраних",
    "text.bodymotion.holdUpTarget": "Ціль показу",
    "text.bodymotion.holdUpTarget.tooltip": "Куди спрямований піднятий предмет",
    "text.bodymotion.holdUpTarget.NONE": "Нікуди",
    "text.bodymotion.holdUpTarget.CAMERA": "На камеру",
    "text.bodymotion.line.animations": "Анімації",
    "text.bodymotion.line.smoothing": "Згладжування",
    "text.bodymotion.line.rotation": "Поворот",
    "text.bodymotion.line.rotationAngle": "Кути нахилу",
    "text.bodymotion.line.holdup": "Показ предметів",
    "text.bodymotion.line.fixes": "Виправлення",
    "text.bodymotion.line.fun": "Розваги",
    "text.bodymotion.tab.settings": "Налаштування",
    "text.bodymotion.tab.holdup": "Показ предметів",
    "text.bodymotion.tab.lantern": "Ліхтарі"
}
"##.as_bytes(),
    ),
    (
        "vi_vn",
        r##"{
 "text.bodymotion.enable.inworldmaprendering": "Bản đồ trong thế giới",
 "text.bodymotion.enable.inworldmaprendering.tooltip": "Hiện bản đồ đang cầm trên tay người chơi ở góc nhìn thứ ba",
 "text.bodymotion.enable.ladderanimation": "Hoạt ảnh leo thang",
 "text.bodymotion.enable.ladderanimation.tooltip": "Cử động tay chân khi leo thang",
 "text.bodymotion.enable.rotatetoladder": "Quay người về phía thang",
 "text.bodymotion.enable.rotatetoladder.tooltip": "Xoay người hướng vào thang khi leo",
 "text.bodymotion.enable.crawling": "Bò",
 "text.bodymotion.enable.crawling.tooltip": "Cúi người khi bò qua khe hẹp",
 "text.bodymotion.enable.eatdrinkanimation": "Ăn và uống",
 "text.bodymotion.enable.eatdrinkanimation.tooltip": "Đưa thức ăn và đồ uống lên miệng",
 "text.bodymotion.enable.rowboatanimation": "Chèo thuyền",
 "text.bodymotion.enable.rowboatanimation.tooltip": "Cử động tay khi chèo thuyền",
 "text.bodymotion.enable.horseanimation": "Cưỡi ngựa",
 "text.bodymotion.enable.horseanimation.tooltip": "Giữ dây cương khi cưỡi ngựa",
 "text.bodymotion.enable.itemSwapAnimation": "Cử động đổi vật phẩm",
 "text.bodymotion.enable.itemSwapAnimation.tooltip": "Một cử động nhỏ khi vật phẩm cầm tay thay đổi",
 "text.bodymotion.enable.petAnimation": "Vuốt ve thú",
 "text.bodymotion.enable.petAnimation.tooltip": "Vuốt một con sói hoặc mèo khi bạn ngồi xuống cạnh nó",
 "text.bodymotion.enable.freezingAnimation": "Đóng băng",
 "text.bodymotion.enable.freezingAnimation.tooltip": "Run rẩy và ôm tay khi bị đóng băng",
 "text.bodymotion.enable.clampCrossbowAnimations": "Giới hạn ngắm nỏ",
 "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "Giới hạn độ xoay người khi ngắm bằng nỏ",
 "text.bodymotion.enable.burningAnimation": "Cháy",
 "text.bodymotion.enable.burningAnimation.tooltip": "Vẫy tay khi bị cháy",
 "text.bodymotion.enable.animationsmoothing": "Làm mượt hoạt ảnh",
 "text.bodymotion.enable.animationsmoothing.tooltip": "Làm mềm cử động tay chân để trông bớt giật",
 "text.bodymotion.disableLegSmoothing": "Không làm mượt chân",
 "text.bodymotion.disableLegSmoothing.tooltip": "Để chân ngoài phần làm mượt hoạt ảnh",
 "text.bodymotion.enable.limitRotationLockToFP": "Chỉ góc nhìn thứ nhất",
 "text.bodymotion.enable.limitRotationLockToFP.tooltip": "Chỉ khóa xoay người ở góc nhìn thứ nhất",
 "text.bodymotion.enable.applyRotationLockToEveryone": "Khóa mọi người chơi",
 "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "Khóa xoay người cho mọi người chơi, không chỉ bạn",
 "text.bodymotion.enable.rotationlocking": "Khóa xoay người",
 "text.bodymotion.enable.rotationlocking.tooltip": "Giữ người quay theo hướng đầu nhìn",
 "text.bodymotion.animateLanterns": "Đèn lồng đung đưa",
 "text.bodymotion.animateLanterns.tooltip": "Cho đèn lồng cầm tay đung đưa",
 "text.bodymotion.enable.holdUpOnlySelf": "Chỉ giơ vật phẩm của bạn",
 "text.bodymotion.enable.holdUpOnlySelf.tooltip": "Chỉ vật phẩm của chính bạn mới được giơ lên khoe",
 "text.bodymotion.enable.tweakElytraAnimation": "Tinh chỉnh elytra",
 "text.bodymotion.enable.tweakElytraAnimation.tooltip": "Cho tư thế lượn bằng elytra trông tự nhiên hơn",
 "text.bodymotion.enable.dontholditemsinbed": "Không cầm đồ khi ngủ",
 "text.bodymotion.enable.dontholditemsinbed.tooltip": "Cất vật phẩm đang cầm khi ngủ",
 "text.bodymotion.enable.freezearmsinbed": "Tay yên khi ngủ",
 "text.bodymotion.enable.freezearmsinbed.tooltip": "Giữ tay nghỉ ngơi khi ngủ",
 "text.bodymotion.enable.offhandhiding": "Ẩn tay phụ khi kéo cung",
 "text.bodymotion.enable.offhandhiding.tooltip": "Ẩn vật phẩm ở tay phụ khi bạn kéo cung",
 "text.bodymotion.enable.narutoRunning": "Chạy kiểu Naruto",
 "text.bodymotion.enable.narutoRunning.tooltip": "Để tay ra sau khi chạy nhanh, kiểu ninja",
 "text.bodymotion.enable.huggingAnimation": "Ôm",
 "text.bodymotion.enable.huggingAnimation.tooltip": "Ôm một người chơi khác khi bạn ngồi xuống cạnh họ",
 "text.bodymotion.enable.fallingAnimation": "Rơi",
 "text.bodymotion.enable.fallingAnimation.tooltip": "Giơ tay khi rơi từ trên cao",
 "text.bodymotion.enable.enableHorseLegAnimation": "Tư thế chân trên ngựa",
 "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "Tạo tư thế cho chân khi cưỡi ngựa",
 "text.bodymotion.ladderAnimationAmplifier": "Độ vung tay khi leo",
 "text.bodymotion.ladderAnimationAmplifier.tooltip": "Tay vung xa thế nào khi leo",
 "text.bodymotion.ladderAnimationArmHeight": "Tầm với tay khi leo",
 "text.bodymotion.ladderAnimationArmHeight.tooltip": "Tay với cao thế nào khi leo",
 "text.bodymotion.ladderAnimationArmSpeed": "Tốc độ tay khi leo",
 "text.bodymotion.ladderAnimationArmSpeed.tooltip": "Tay leo nhanh thế nào",
 "text.bodymotion.smoothingSpeed": "Độ làm mượt",
 "text.bodymotion.smoothingSpeed.tooltip": "Hoạt ảnh được làm mượt mạnh thế nào",
 "text.bodymotion.maxNormalAngle": "Góc thường",
 "text.bodymotion.maxNormalAngle.tooltip": "Góc người giữ với đầu khi chơi bình thường",
 "text.bodymotion.maxBlockingAngle": "Góc khi đỡ",
 "text.bodymotion.maxBlockingAngle.tooltip": "Góc người giữ khi đỡ bằng khiên",
 "text.bodymotion.holdUpItemOffset": "Độ lệch vật phẩm giơ lên",
 "text.bodymotion.holdUpItemOffset.tooltip": "Đẩy vật phẩm được giơ lên lên hoặc xuống",
 "text.bodymotion.holdUpCameraOffset": "Độ lệch camera khi giơ",
 "text.bodymotion.holdUpCameraOffset.tooltip": "Đẩy vật phẩm được giơ lại gần hoặc ra xa camera",
 "text.bodymotion.rotationlock": "Xoay người",
 "text.bodymotion.rotationlock.tooltip": "Cách người khóa theo đầu",
 "text.bodymotion.rotationlock.NONE": "Tắt",
 "text.bodymotion.rotationlock.FIXED": "Cố định",
 "text.bodymotion.rotationlock.SMOOTH": "Mượt",
 "text.bodymotion.holdUpItemsMode": "Chế độ giơ vật phẩm",
 "text.bodymotion.holdUpItemsMode.tooltip": "Vật phẩm nào được giơ lên khoe",
 "text.bodymotion.holdUpItemsMode.CONFIG": "Chỉ đồ đã chọn",
 "text.bodymotion.holdUpItemsMode.ALL": "Mọi thứ",
 "text.bodymotion.holdUpItemsMode.NONE": "Không gì cả",
 "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "Mọi thứ trừ đồ đã chọn",
 "text.bodymotion.holdUpTarget": "Hướng giơ vật phẩm",
 "text.bodymotion.holdUpTarget.tooltip": "Vật phẩm được giơ hướng về đâu",
 "text.bodymotion.holdUpTarget.NONE": "Không",
 "text.bodymotion.holdUpTarget.CAMERA": "Camera",
 "text.bodymotion.line.animations": "Hoạt ảnh",
 "text.bodymotion.line.smoothing": "Làm mượt",
 "text.bodymotion.line.rotation": "Xoay người",
 "text.bodymotion.line.rotationAngle": "Góc người",
 "text.bodymotion.line.holdup": "Giơ vật phẩm",
 "text.bodymotion.line.fixes": "Sửa lỗi",
 "text.bodymotion.line.fun": "Vui",
 "text.bodymotion.tab.settings": "Cài đặt",
 "text.bodymotion.tab.holdup": "Giơ vật phẩm",
 "text.bodymotion.tab.lantern": "Đèn lồng"
}
"##.as_bytes(),
    ),
    (
        "zh_cn",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "世界中的地图",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "让玩家手中拿着的地图在第三人称下显示出来",
    "text.bodymotion.enable.ladderanimation": "攀爬动画",
    "text.bodymotion.enable.ladderanimation.tooltip": "爬梯子时摆动手臂和双腿",
    "text.bodymotion.enable.rotatetoladder": "面向梯子",
    "text.bodymotion.enable.rotatetoladder.tooltip": "爬梯子时身体朝向梯子",
    "text.bodymotion.enable.crawling": "爬行",
    "text.bodymotion.enable.crawling.tooltip": "钻过缝隙时压低身体",
    "text.bodymotion.enable.eatdrinkanimation": "进食与饮水",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "把拿着的食物和饮品举到嘴边",
    "text.bodymotion.enable.rowboatanimation": "划船",
    "text.bodymotion.enable.rowboatanimation.tooltip": "划船时摆动手臂",
    "text.bodymotion.enable.horseanimation": "骑马",
    "text.bodymotion.enable.horseanimation.tooltip": "骑马时握住缰绳",
    "text.bodymotion.enable.itemSwapAnimation": "切换物品",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "手持物品切换时播放一个小动作",
    "text.bodymotion.enable.petAnimation": "抚摸动物",
    "text.bodymotion.enable.petAnimation.tooltip": "蹲在狼或猫旁边时抚摸它们",
    "text.bodymotion.enable.freezingAnimation": "冻结",
    "text.bodymotion.enable.freezingAnimation.tooltip": "被冻住时发抖并抱住手臂",
    "text.bodymotion.enable.clampCrossbowAnimations": "弩瞄准限制",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "用弩瞄准时限制身体转动的幅度",
    "text.bodymotion.enable.burningAnimation": "着火",
    "text.bodymotion.enable.burningAnimation.tooltip": "着火时挥舞手臂",
    "text.bodymotion.enable.animationsmoothing": "动画平滑",
    "text.bodymotion.enable.animationsmoothing.tooltip": "让手臂和腿的动作更柔和、不那么生硬",
    "text.bodymotion.disableLegSmoothing": "不平滑腿部",
    "text.bodymotion.disableLegSmoothing.tooltip": "腿部动作不参与平滑",
    "text.bodymotion.enable.limitRotationLockToFP": "仅第一人称",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "只在第一人称视角下应用旋转锁定",
    "text.bodymotion.enable.applyRotationLockToEveryone": "锁定所有玩家",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "旋转锁定应用于所有玩家，而不只是你",
    "text.bodymotion.enable.rotationlocking": "身体旋转锁定",
    "text.bodymotion.enable.rotationlocking.tooltip": "让身体始终朝着头部看的方向",
    "text.bodymotion.animateLanterns": "摇摆的灯笼",
    "text.bodymotion.animateLanterns.tooltip": "让手持的灯笼在手中摇摆",
    "text.bodymotion.enable.holdUpOnlySelf": "只展示自己的物品",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "只有你自己的物品会被举起展示",
    "text.bodymotion.enable.tweakElytraAnimation": "鞘翅微调",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "让鞘翅飞行的姿势更自然",
    "text.bodymotion.enable.dontholditemsinbed": "睡觉时收起物品",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "睡觉时把手持物品收起来",
    "text.bodymotion.enable.freezearmsinbed": "睡觉时手臂不动",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "睡觉时保持手臂静止",
    "text.bodymotion.enable.offhandhiding": "拉弓时隐藏副手",
    "text.bodymotion.enable.offhandhiding.tooltip": "拉弓时隐藏副手中的物品",
    "text.bodymotion.enable.narutoRunning": "火影跑",
    "text.bodymotion.enable.narutoRunning.tooltip": "奔跑时把手臂甩在身后，忍者风格",
    "text.bodymotion.enable.huggingAnimation": "拥抱",
    "text.bodymotion.enable.huggingAnimation.tooltip": "蹲着靠近其他玩家时拥抱对方",
    "text.bodymotion.enable.fallingAnimation": "下落",
    "text.bodymotion.enable.fallingAnimation.tooltip": "从高处下落时举起手臂",
    "text.bodymotion.enable.enableHorseLegAnimation": "马匹腿部姿势",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "骑马时摆出腿部姿势",
    "text.bodymotion.ladderAnimationAmplifier": "攀爬手臂摆幅",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "爬梯时手臂摆动的幅度",
    "text.bodymotion.ladderAnimationArmHeight": "攀爬手臂高度",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "爬梯时手臂伸到的高度",
    "text.bodymotion.ladderAnimationArmSpeed": "攀爬手臂速度",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "爬梯时手臂的速度",
    "text.bodymotion.smoothingSpeed": "平滑强度",
    "text.bodymotion.smoothingSpeed.tooltip": "动画被平滑的程度",
    "text.bodymotion.maxNormalAngle": "常规身体角度",
    "text.bodymotion.maxNormalAngle.tooltip": "正常游戏中身体与头部的夹角",
    "text.bodymotion.maxBlockingAngle": "格挡身体角度",
    "text.bodymotion.maxBlockingAngle.tooltip": "用盾牌格挡时身体的角度",
    "text.bodymotion.holdUpItemOffset": "展示物品偏移",
    "text.bodymotion.holdUpItemOffset.tooltip": "把举起的物品上移或下移",
    "text.bodymotion.holdUpCameraOffset": "相机偏移",
    "text.bodymotion.holdUpCameraOffset.tooltip": "把举起的物品靠近或远离相机",
    "text.bodymotion.rotationlock": "身体旋转",
    "text.bodymotion.rotationlock.tooltip": "身体锁定到头部的方式",
    "text.bodymotion.rotationlock.NONE": "关",
    "text.bodymotion.rotationlock.FIXED": "固定",
    "text.bodymotion.rotationlock.SMOOTH": "平滑",
    "text.bodymotion.holdUpItemsMode": "展示模式",
    "text.bodymotion.holdUpItemsMode.tooltip": "哪些手持物品会被举起展示",
    "text.bodymotion.holdUpItemsMode.CONFIG": "仅选中的",
    "text.bodymotion.holdUpItemsMode.ALL": "全部",
    "text.bodymotion.holdUpItemsMode.NONE": "无",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "选中以外的全部",
    "text.bodymotion.holdUpTarget": "展示目标",
    "text.bodymotion.holdUpTarget.tooltip": "举起的物品指向哪里",
    "text.bodymotion.holdUpTarget.NONE": "无",
    "text.bodymotion.holdUpTarget.CAMERA": "相机",
    "text.bodymotion.line.animations": "动画",
    "text.bodymotion.line.smoothing": "平滑",
    "text.bodymotion.line.rotation": "旋转",
    "text.bodymotion.line.rotationAngle": "身体角度",
    "text.bodymotion.line.holdup": "展示物品",
    "text.bodymotion.line.fixes": "修正",
    "text.bodymotion.line.fun": "趣味",
    "text.bodymotion.tab.settings": "设置",
    "text.bodymotion.tab.holdup": "展示物品",
    "text.bodymotion.tab.lantern": "灯笼"
}
"##.as_bytes(),
    ),
    (
        "zh_tw",
        r##"{
    "text.bodymotion.enable.inworldmaprendering": "世界中的地圖",
    "text.bodymotion.enable.inworldmaprendering.tooltip": "讓玩家手中拿著的地圖在第三人稱下顯示出來",
    "text.bodymotion.enable.ladderanimation": "攀爬動畫",
    "text.bodymotion.enable.ladderanimation.tooltip": "爬梯子時擺動手臂和雙腿",
    "text.bodymotion.enable.rotatetoladder": "面向梯子",
    "text.bodymotion.enable.rotatetoladder.tooltip": "爬梯子時身體朝向梯子",
    "text.bodymotion.enable.crawling": "爬行",
    "text.bodymotion.enable.crawling.tooltip": "鑽過縫隙時壓低身體",
    "text.bodymotion.enable.eatdrinkanimation": "進食與飲水",
    "text.bodymotion.enable.eatdrinkanimation.tooltip": "把拿著的食物和飲品舉到嘴邊",
    "text.bodymotion.enable.rowboatanimation": "划船",
    "text.bodymotion.enable.rowboatanimation.tooltip": "划船時擺動手臂",
    "text.bodymotion.enable.horseanimation": "騎馬",
    "text.bodymotion.enable.horseanimation.tooltip": "騎馬時握住韁繩",
    "text.bodymotion.enable.itemSwapAnimation": "切換物品",
    "text.bodymotion.enable.itemSwapAnimation.tooltip": "手持物品切換時播放一個小動作",
    "text.bodymotion.enable.petAnimation": "撫摸動物",
    "text.bodymotion.enable.petAnimation.tooltip": "蹲在狼或貓旁邊時撫摸牠們",
    "text.bodymotion.enable.freezingAnimation": "凍結",
    "text.bodymotion.enable.freezingAnimation.tooltip": "被凍住時發抖並抱住手臂",
    "text.bodymotion.enable.clampCrossbowAnimations": "弩瞄準限制",
    "text.bodymotion.enable.clampCrossbowAnimations.tooltip": "用弩瞄準時限制身體轉動的幅度",
    "text.bodymotion.enable.burningAnimation": "著火",
    "text.bodymotion.enable.burningAnimation.tooltip": "著火時揮舞手臂",
    "text.bodymotion.enable.animationsmoothing": "動畫平滑",
    "text.bodymotion.enable.animationsmoothing.tooltip": "讓手臂和腿的動作更柔和、不那麼生硬",
    "text.bodymotion.disableLegSmoothing": "不平滑腿部",
    "text.bodymotion.disableLegSmoothing.tooltip": "腿部動作不參與平滑",
    "text.bodymotion.enable.limitRotationLockToFP": "僅第一人稱",
    "text.bodymotion.enable.limitRotationLockToFP.tooltip": "只在第一人稱視角下應用旋轉鎖定",
    "text.bodymotion.enable.applyRotationLockToEveryone": "鎖定所有玩家",
    "text.bodymotion.enable.applyRotationLockToEveryone.tooltip": "旋轉鎖定應用於所有玩家，而不只是你",
    "text.bodymotion.enable.rotationlocking": "身體旋轉鎖定",
    "text.bodymotion.enable.rotationlocking.tooltip": "讓身體始終朝著頭部看的方向",
    "text.bodymotion.animateLanterns": "搖擺的燈籠",
    "text.bodymotion.animateLanterns.tooltip": "讓手持的燈籠在手中搖擺",
    "text.bodymotion.enable.holdUpOnlySelf": "只展示自己的物品",
    "text.bodymotion.enable.holdUpOnlySelf.tooltip": "只有你自己的物品會被舉起展示",
    "text.bodymotion.enable.tweakElytraAnimation": "鞘翅微調",
    "text.bodymotion.enable.tweakElytraAnimation.tooltip": "讓鞘翅飛行的姿勢更自然",
    "text.bodymotion.enable.dontholditemsinbed": "睡覺時收起物品",
    "text.bodymotion.enable.dontholditemsinbed.tooltip": "睡覺時把手持物品收起來",
    "text.bodymotion.enable.freezearmsinbed": "睡覺時手臂不動",
    "text.bodymotion.enable.freezearmsinbed.tooltip": "睡覺時保持手臂靜止",
    "text.bodymotion.enable.offhandhiding": "拉弓時隱藏副手",
    "text.bodymotion.enable.offhandhiding.tooltip": "拉弓時隱藏副手中的物品",
    "text.bodymotion.enable.narutoRunning": "火影跑",
    "text.bodymotion.enable.narutoRunning.tooltip": "奔跑時把手臂甩在身後，忍者風格",
    "text.bodymotion.enable.huggingAnimation": "擁抱",
    "text.bodymotion.enable.huggingAnimation.tooltip": "蹲著靠近其他玩家時擁抱對方",
    "text.bodymotion.enable.fallingAnimation": "下落",
    "text.bodymotion.enable.fallingAnimation.tooltip": "從高處下落時舉起手臂",
    "text.bodymotion.enable.enableHorseLegAnimation": "馬匹腿部姿勢",
    "text.bodymotion.enable.enableHorseLegAnimation.tooltip": "騎馬時擺出腿部姿勢",
    "text.bodymotion.ladderAnimationAmplifier": "攀爬手臂擺幅",
    "text.bodymotion.ladderAnimationAmplifier.tooltip": "爬梯時手臂擺動的幅度",
    "text.bodymotion.ladderAnimationArmHeight": "攀爬手臂高度",
    "text.bodymotion.ladderAnimationArmHeight.tooltip": "爬梯時手臂伸到的高度",
    "text.bodymotion.ladderAnimationArmSpeed": "攀爬手臂速度",
    "text.bodymotion.ladderAnimationArmSpeed.tooltip": "爬梯時手臂的速度",
    "text.bodymotion.smoothingSpeed": "平滑強度",
    "text.bodymotion.smoothingSpeed.tooltip": "動畫被平滑的程度",
    "text.bodymotion.maxNormalAngle": "常規身體角度",
    "text.bodymotion.maxNormalAngle.tooltip": "正常遊戲中身體與頭部的夾角",
    "text.bodymotion.maxBlockingAngle": "格擋身體角度",
    "text.bodymotion.maxBlockingAngle.tooltip": "用盾牌格擋時身體的角度",
    "text.bodymotion.holdUpItemOffset": "展示物品偏移",
    "text.bodymotion.holdUpItemOffset.tooltip": "把舉起的物品上移或下移",
    "text.bodymotion.holdUpCameraOffset": "相機偏移",
    "text.bodymotion.holdUpCameraOffset.tooltip": "把舉起的物品靠近或遠離相機",
    "text.bodymotion.rotationlock": "身體旋轉",
    "text.bodymotion.rotationlock.tooltip": "身體鎖定到頭部的方式",
    "text.bodymotion.rotationlock.NONE": "關",
    "text.bodymotion.rotationlock.FIXED": "固定",
    "text.bodymotion.rotationlock.SMOOTH": "平滑",
    "text.bodymotion.holdUpItemsMode": "展示模式",
    "text.bodymotion.holdUpItemsMode.tooltip": "哪些手持物品會被舉起展示",
    "text.bodymotion.holdUpItemsMode.CONFIG": "僅選中的",
    "text.bodymotion.holdUpItemsMode.ALL": "全部",
    "text.bodymotion.holdUpItemsMode.NONE": "無",
    "text.bodymotion.holdUpItemsMode.CONFIG_INVERTED": "選中以外的全部",
    "text.bodymotion.holdUpTarget": "展示目標",
    "text.bodymotion.holdUpTarget.tooltip": "舉起的物品指向哪裡",
    "text.bodymotion.holdUpTarget.NONE": "無",
    "text.bodymotion.holdUpTarget.CAMERA": "相機",
    "text.bodymotion.line.animations": "動畫",
    "text.bodymotion.line.smoothing": "平滑",
    "text.bodymotion.line.rotation": "旋轉",
    "text.bodymotion.line.rotationAngle": "身體角度",
    "text.bodymotion.line.holdup": "展示物品",
    "text.bodymotion.line.fixes": "修正",
    "text.bodymotion.line.fun": "趣味",
    "text.bodymotion.tab.settings": "設定",
    "text.bodymotion.tab.holdup": "展示物品",
    "text.bodymotion.tab.lantern": "燈籠"
}
"##.as_bytes(),
    ),
];

thread_local! {
    /// Each language's parsed table, parsed once per run.
    static LANG_TABLES: std::cell::RefCell<
        std::collections::HashMap<&'static str, std::collections::HashMap<String, String>>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// translated string `key` for `lang`: its own file, else en_us.
/// Every file we ship is complete, and en_us is the net for languages we
/// don't ship at all.
pub fn lang_text(lang: &str, key: &str) -> Option<String> {
    let code = LANG_FILES
        .iter()
        .find(|(l, _)| lang.eq_ignore_ascii_case(l))
        .map(|(l, _)| *l)
        .unwrap_or("en_us");
    LANG_TABLES.with(|t| {
        let mut tables = t.borrow_mut();
        let mut get = |code: &'static str| {
            tables
                .entry(code)
                .or_insert_with(|| {
                    let bytes = LANG_FILES
                        .iter()
                        .find(|(l, _)| *l == code)
                        .map(|(_, b)| *b)
                        .unwrap_or(b"{}");
                    serde_json::from_slice(bytes).unwrap_or_default()
                })
                .get(key)
                .filter(|s| !s.is_empty())
                .cloned()
        };
        get(code).or_else(|| if code == "en_us" { None } else { get("en_us") })
    })
}

/// Each toggle's translation key (the same order as `get`/`click`).
const TOGGLE_KEYS: [&str; 27] = [
    "text.bodymotion.enable.inworldmaprendering",
    "text.bodymotion.enable.ladderanimation",
    "text.bodymotion.enable.rotatetoladder",
    "text.bodymotion.enable.crawling",
    "text.bodymotion.enable.eatdrinkanimation",
    "text.bodymotion.enable.rowboatanimation",
    "text.bodymotion.enable.horseanimation",
    "text.bodymotion.enable.itemSwapAnimation",
    "text.bodymotion.enable.petAnimation",
    "text.bodymotion.enable.freezingAnimation",
    "text.bodymotion.enable.clampCrossbowAnimations",
    "text.bodymotion.enable.burningAnimation",
    "text.bodymotion.enable.animationsmoothing",
    "text.bodymotion.disableLegSmoothing",
    "text.bodymotion.enable.limitRotationLockToFP",
    "text.bodymotion.enable.applyRotationLockToEveryone",
    "text.bodymotion.enable.rotationlocking",
    "text.bodymotion.animateLanterns",
    "text.bodymotion.enable.holdUpOnlySelf",
    "text.bodymotion.enable.tweakElytraAnimation",
    "text.bodymotion.enable.dontholditemsinbed",
    "text.bodymotion.enable.freezearmsinbed",
    "text.bodymotion.enable.offhandhiding",
    "text.bodymotion.enable.narutoRunning",
    "text.bodymotion.enable.huggingAnimation",
    "text.bodymotion.enable.fallingAnimation",
    "text.bodymotion.enable.enableHorseLegAnimation",
];

/// Each slider's translation key (the same order as `slider`).
const SLIDER_KEYS: [&str; 8] = [
    "text.bodymotion.ladderAnimationAmplifier",
    "text.bodymotion.ladderAnimationArmHeight",
    "text.bodymotion.ladderAnimationArmSpeed",
    "text.bodymotion.smoothingSpeed",
    "text.bodymotion.maxNormalAngle",
    "text.bodymotion.maxBlockingAngle",
    "text.bodymotion.holdUpItemOffset",
    "text.bodymotion.holdUpCameraOffset",
];

/// Each choice's translation key (the same order as `choice`).
const CHOICE_KEYS: [&str; 3] = [
    "text.bodymotion.rotationlock",
    "text.bodymotion.holdUpItemsMode",
    "text.bodymotion.holdUpTarget",
];

/// The enum constant name per choice value (enum variants).
const CHOICE_VALUES: &[&[&str]] = &[
    &["NONE", "FIXED", "SMOOTH"],
    &["CONFIG", "ALL", "NONE", "CONFIG_INVERTED"],
    &["NONE", "CAMERA"],
];

/// The headings' translation keys (`text.bodymotion.line.*`). the mod's
/// "Unfinished/Deprecated" heading is gone: its falling animation moved into
/// Fun, finished.
const HEADING_KEYS: [&str; 7] = [
    "text.bodymotion.line.animations",
    "text.bodymotion.line.smoothing",
    "text.bodymotion.line.rotation",
    "text.bodymotion.line.rotationAngle",
    "text.bodymotion.line.holdup",
    "text.bodymotion.line.fixes",
    "text.bodymotion.line.fun",
];

/// The tabs' translation keys (`text.bodymotion.tab.*`).
const TAB_KEYS: [&str; 3] = [
    "text.bodymotion.tab.settings",
    "text.bodymotion.tab.holdup",
    "text.bodymotion.tab.lantern",
];

/// The screen's title: own name, not a translated key.
pub fn title(lang: &str) -> &'static str {
    if russian(lang) {
        "Настройки Body Motion"
    } else if lang.to_ascii_lowercase().starts_with("vi") {
        "Cài đặt Body Motion"
    } else {
        "Body Motion Settings"
    }
}

/// `text.bodymotion.tab.settings` for the Settings tab.
pub fn tab_label(lang: &str) -> String {
    tab_label_by_tab(0, lang)
}

/// `text.bodymotion.tab.settings` for Settings tab, `text.bodymotion.tab.holdup` for Hold Up
/// Items tab, `text.bodymotion.tab.lantern` for Lanterns tab.
pub fn tab_label_by_tab(tab: usize, lang: &str) -> String {
    let key = TAB_KEYS.get(tab).copied().unwrap_or("");
    lang_text(lang, key).unwrap_or_default()
}

/// The headings of the Settings tab (`text.bodymotion.line.*`).
pub fn heading(i: usize, lang: &str) -> String {
    let key = HEADING_KEYS.get(i).copied().unwrap_or("");
    lang_text(lang, key).unwrap_or_default()
}

/// The label of the greyed-out row `i` (a row whose animation is not ported).
pub fn disabled(i: usize, lang: &str) -> String {
    match i {
        0 => lang_text(lang, TOGGLE_KEYS[26]).unwrap_or_default(),
        _ => String::new(),
    }
}

/// The settings' descriptions (`key.tooltip` strings), for the screen's hover
/// boxes.
pub fn toggle_tooltip(i: usize, lang: &str) -> String {
    lang_text(
        lang,
        &format!("{}.tooltip", TOGGLE_KEYS.get(i).copied().unwrap_or("")),
    )
    .unwrap_or_default()
}

pub fn slider_tooltip(i: usize, lang: &str) -> String {
    lang_text(
        lang,
        &format!("{}.tooltip", SLIDER_KEYS.get(i).copied().unwrap_or("")),
    )
    .unwrap_or_default()
}

pub fn choice_tooltip(i: usize, lang: &str) -> String {
    lang_text(
        lang,
        &format!("{}.tooltip", CHOICE_KEYS.get(i).copied().unwrap_or("")),
    )
    .unwrap_or_default()
}

/// The toggle `i`'s name (the same order as `get`/`click`).
pub fn name(i: usize, lang: &str) -> String {
    let key = TOGGLE_KEYS.get(i).copied().unwrap_or("");
    lang_text(lang, key).unwrap_or_default()
}

/// The slider `i`'s name (the same order as `slider`).
pub fn slider_name(i: usize, lang: &str) -> String {
    let key = SLIDER_KEYS.get(i).copied().unwrap_or("");
    lang_text(lang, key).unwrap_or_default()
}

/// A slider's whole button label: `Name: value`.
pub fn slider_text(i: usize, v: f32, lang: &str) -> String {
    format!(
        "{}: {}",
        slider_name(i, lang),
        number_text(v, russian(lang))
    )
}

/// The choice `i`'s name (the same order as `choice`).
pub fn choice_name(i: usize, lang: &str) -> String {
    let key = CHOICE_KEYS.get(i).copied().unwrap_or("");
    lang_text(lang, key).unwrap_or_default()
}

/// The choice `i`'s value `n` as its button shows it (the
/// `text.bodymotion.<key>.<ENUM>` strings).
pub fn choice_value(i: usize, n: usize, lang: &str) -> String {
    let key = CHOICE_KEYS.get(i).copied().unwrap_or("");
    let value = CHOICE_VALUES
        .get(i)
        .and_then(|v| v.get(n))
        .copied()
        .unwrap_or("");
    lang_text(lang, &format!("{}.{}", key, value)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_by_default() {
        let s = Settings::load(|_| None);
        assert!(s.enabled);
        assert!(s.eat_drink);
        assert!(s.sleep);
        assert!(s.maps);
        assert!(s.offhand_hiding);
        assert_eq!(s.labels("en_us").len(), TOGGLE_COUNT);
        assert_eq!(s.rotation_mode, RotationLock::None);
        assert_eq!(s.hold_up_mode, HoldUpMode::Config);
        assert_eq!(s.hold_up_target, HoldUpTarget::Camera);
    }

    #[test]
    fn false_turns_each_off_and_back() {
        let mut s = Settings::load(|_| Some("false".into()));
        assert!(!s.enabled);
        assert!(!s.eat_drink);
        s.click(4);
        assert!(s.eat_drink);
        s.click(4);
        assert!(!s.eat_drink);
    }

    #[test]
    fn labels_follow_language_and_state() {
        let s = Settings::default();
        assert_eq!(s.labels("en_us")[4], "Eating And Drinking: On");
        assert_eq!(s.labels("ru_ru")[3], "Ползание: Вкл.");
        let mut off = Settings::default();
        off.click(3);
        assert_eq!(off.labels("ru_ru")[3], "Ползание: Выкл.");
        // Unknown language falls back to English.
        assert_eq!(s.labels("xx_xx")[11], "Burning: On");
        assert_eq!(s.labels("en_us")[0], "Maps In The World: On");
        assert_eq!(
            s.labels("en_us")[22],
            "Hide Offhand While Drawing A Bow: On"
        );
    }

    #[test]
    fn saved_round_trips() {
        let s = Settings {
            enabled: false,
            crawling: false,
            maps: false,
            rotation_mode: RotationLock::Smooth,
            hold_up_mode: HoldUpMode::All,
            ladder_arm_height: 2.4,
            smoothing_speed: 0.5,
            ..Settings::default()
        };
        let saved = s.saved();
        let loaded = Settings::load(|k| saved.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()));
        assert!(!loaded.enabled);
        assert!(!loaded.crawling);
        assert!(!loaded.maps);
        assert_eq!(loaded.rotation_mode, RotationLock::Smooth);
        assert_eq!(loaded.hold_up_mode, HoldUpMode::All);
        assert_eq!(loaded.ladder_arm_height, 2.4);
        assert_eq!(loaded.smoothing_speed, 0.5);
        assert!(loaded.burning);
    }

    #[test]
    fn saved_omits_retired_bow_keys() {
        let saved = Settings::default().saved();
        assert!(!saved.iter().any(|(k, _)| k == "bodymotion.bow_pose"));
        assert!(!saved.iter().any(|(k, _)| k == "bodymotion.bow_lock"));
    }

    #[test]
    fn old_bow_config_is_ignored_and_others_load() {
        let mut map = std::collections::HashMap::new();
        map.insert("bodymotion.bow_pose".to_string(), "CUSTOM_V1".to_string());
        map.insert("bodymotion.bow_lock".to_string(), "true".to_string());
        map.insert("bodymotion.map3d".to_string(), "false".to_string());
        let s = Settings::load(|k| map.get(k).cloned());
        assert!(!s.maps);
    }

    #[test]
    fn get_set_reset_round_trip() {
        let mut s = Settings::default();
        assert!(s.get(0));
        s.set(0, false);
        assert!(!s.get(0));
        s.click(0);
        assert!(s.get(0));
        s.reset();
        assert!(s.get(0));
        assert!(s.get(22));
        assert!(!s.get(99));
        s.set(99, false);
    }

    #[test]
    fn sliders_snap_and_format() {
        let mut s = Settings::default();
        assert_eq!(s.slider(0), 0.28);
        s.set_slider(0, 0.333);
        assert_eq!(s.slider(0), 0.33);
        s.set_slider(0, 9.0);
        assert_eq!(s.slider(0), 0.5);
        s.set_slider(6, -0.5);
        assert_eq!(s.slider(6), -0.5);
        assert_eq!(
            slider_text(0, 0.35, "ru_ru"),
            "Размах рук на лестнице: 0,35"
        );
        assert_eq!(slider_text(4, 50.0, "en_us"), "Normal Angle: 50");
        assert_eq!(slider_text(3, 0.2, "ru_ru"), "Сила сглаживания: 0,2");
        assert_eq!(slider_text(6, 0.0, "ru_ru"), "Смещение при показе: 0");
    }

    #[test]
    fn choices_cycle() {
        let mut s = Settings::default();
        assert_eq!(s.choice(0), 0);
        s.cycle_choice(0);
        assert_eq!(s.rotation_mode, RotationLock::Fixed);
        s.cycle_choice(0);
        assert_eq!(s.rotation_mode, RotationLock::Smooth);
        assert_eq!(choice_len(1), 4);
        s.cycle_choice(1);
        assert_eq!(s.hold_up_mode, HoldUpMode::All);
        s.cycle_choice(2);
        assert_eq!(s.hold_up_target, HoldUpTarget::None);
    }

    #[test]
    fn rows_match_the_screen_order() {
        assert_eq!(row(0), Row::Heading(0));
        assert_eq!(row(1), Row::Toggle(0));
        assert_eq!(row(4), Row::Slider(0));
        assert_eq!(row(11), Row::Toggle(26));
        assert_eq!(row(15), Row::Toggle(10));
        assert_eq!(row(24), Row::Choice(0));
        assert_eq!(row(29), Row::Heading(3));
        assert_eq!(row(30), Row::Slider(4));
        assert_eq!(row(33), Row::Heading(4));
        assert_eq!(row(34), Row::Choice(1));
        assert_eq!(row(36), Row::Slider(6));
        assert_eq!(row(37), Row::Choice(2));
        assert_eq!(row(39), Row::Toggle(18));
        assert_eq!(row(41), Row::Heading(5));
        assert_eq!(row(47), Row::Heading(6));
        assert_eq!(row(50), Row::Toggle(25));
        assert_eq!(row(ROW_COUNT), Row::Blank);
    }

    #[test]
    fn screen_texts() {
        assert_eq!(title("en_us"), "Body Motion Settings");
        assert_eq!(title("ru_ru"), "Настройки Body Motion");
        assert_eq!(tab_label("ru_ru"), "Настройки");
        assert_eq!(tab_label_by_tab(1, "ru_ru"), "Показ предметов");
        assert_eq!(heading(0, "en_us"), "Animations");
        assert_eq!(heading(5, "ru_ru"), "Исправления");
        assert_eq!(heading(3, "ru_ru"), "Углы наклона");
        assert_eq!(tab_label_by_tab(2, "ru_ru"), "Фонари");
        assert_eq!(disabled(0, "ru_ru"), "Позы ног на лошади");
        assert_eq!(name(8, "ru_ru"), "Поглаживание");
        assert_eq!(name(10, "ru_ru"), "Ограничение прицеливания");
        assert_eq!(name(17, "ru_ru"), "Качающиеся фонари");
        assert_eq!(name(25, "en_us"), "Falling");
        assert_eq!(name(25, "ru_ru"), "Падение");
        assert_eq!(choice_value(1, 3, "ru_ru"), "Всё, кроме выбранных");
        assert!(!toggle_tooltip(0, "ru_ru").is_empty());
        assert!(!toggle_tooltip(17, "ru_ru").is_empty());
        assert!(russian("ru_ru"));
        assert!(!russian("en_us"));
        assert_eq!(name(22, "en_us"), "Hide Offhand While Drawing A Bow");
        assert_eq!(choice_name(0, "ru_ru"), "Поворот тела");
        assert_eq!(choice_value(0, 0, "ru_ru"), "Выкл.");
    }

    #[test]
    fn lang_files_parse_and_en_us_has_all_tooltips() {
        for (lang, bytes) in LANG_FILES {
            let _: serde_json::Value = serde_json::from_slice(bytes).expect(lang);
            let text = std::str::from_utf8(bytes).expect(lang);
            assert!(
                !text.contains("text.nea"),
                "{lang} still carries text.nea keys"
            );
        }
        let mut tips = 0;
        for keys in [
            TOGGLE_KEYS.as_slice(),
            SLIDER_KEYS.as_slice(),
            CHOICE_KEYS.as_slice(),
        ] {
            for k in keys {
                let tip = lang_text("en_us", &format!("{k}.tooltip")).expect(k);
                assert!(!tip.is_empty(), "{k}");
                tips += 1;
            }
        }
        assert_eq!(
            tips,
            TOGGLE_KEYS.len() + SLIDER_KEYS.len() + CHOICE_KEYS.len()
        );
    }

    /// Every language we ship must resolve a non-empty string for every name,
    /// tooltip, choice value, heading and tab on the screen, and no value may
    /// carry a "[WIP] ..."-style marker.
    #[test]
    fn every_language_is_fully_translated() {
        let langs = [
            "de_at", "de_ch", "de_de", "en_us", "fr_fr", "pl_pl", "pt_br", "pt_pt", "ru_ru",
            "sv_se", "tr_tr", "uk_ua", "zh_cn", "zh_tw",
        ];
        let mut keys: Vec<String> = TOGGLE_KEYS
            .iter()
            .chain(&SLIDER_KEYS)
            .chain(&CHOICE_KEYS)
            .flat_map(|k| [k.to_string(), format!("{k}.tooltip")])
            .collect();
        for (values, key) in CHOICE_VALUES.iter().zip(&CHOICE_KEYS) {
            for v in *values {
                keys.push(format!("{key}.{v}"));
            }
        }
        keys.extend(HEADING_KEYS.iter().map(|k| k.to_string()));
        keys.extend(TAB_KEYS.iter().map(|k| k.to_string()));
        for lang in langs {
            for key in &keys {
                let text = lang_text(lang, key).unwrap_or_else(|| panic!("{lang} misses {key}"));
                assert!(!text.trim().is_empty(), "{lang} has empty {key}");
                assert!(
                    !text.starts_with('[') && !text.starts_with('【'),
                    "{lang} {key} carries a WIP marker: {text}"
                );
            }
        }
    }
}
