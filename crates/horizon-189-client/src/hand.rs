//! `ItemRenderer.renderItemInFirstPerson` and `EntityRenderer`'s camera
//! effects (hurt tilt, death roll, view bobbing). The hand is built in view
//! space and drawn after the world with its own 70-degree projection and a
//! cleared depth buffer, as `renderHand` does.
use crate::terrain::{Registry, Vertex};
use glam::{Mat4, Vec3};
use horizon_physics_189::player::Player;
use horizon_protocol_47::nbt::Item;
use std::f32::consts::PI;

/// The per-tick state the hand and camera interpolate between.
#[derive(Clone, Debug)]
pub struct Tracked {
    /// `itemToRender`.
    pub item: Option<Item>,
    /// Previous and current `equippedProgress`.
    pub equip: [f32; 2],
    /// Previous and current `renderArmPitch`/`renderArmYaw`.
    pub arm: [[f32; 2]; 2],
    /// Previous and current `distanceWalkedModified`.
    pub walked: [f32; 2],
    /// Previous and current `cameraYaw`/`cameraPitch`.
    pub camera: [[f32; 2]; 2],
    /// `hurtTime`, set to ten by damage and counted down each tick.
    pub hurt: u8,
    /// `deathTime` while dead.
    pub dead: Option<u32>,
    /// Ticks the held item has been in use.
    pub using: Option<u32>,
    /// Previous and current `fovModifierHand`, eased each tick toward
    /// `fov_modifier`.
    pub fov: [f32; 2],
}

impl Default for Tracked {
    fn default() -> Self {
        Self {
            item: None,
            equip: [0.0; 2],
            arm: [[0.0; 2]; 2],
            walked: [0.0; 2],
            camera: [[0.0; 2]; 2],
            hurt: 0,
            dead: None,
            using: None,
            // fovModifierHand starts at 1 (no change).
            fov: [1.0; 2],
        }
    }
}

/// `AbstractClientPlayer.getFovModifier` (`bet.o`): flying widens by 1.1,
/// then the movement-speed attribute against the walk speed (sprinting and
/// Speed widen, Slowness narrows), and drawing a bow narrows by up to 15%.
pub fn fov_modifier(flying: bool, speed: f64, walk_speed: f32, bow_ticks: Option<u32>) -> f32 {
    let mut f = if flying { 1.1f32 } else { 1.0 };
    f = (f64::from(f) * ((speed / f64::from(walk_speed) + 1.0) / 2.0)) as f32;
    if walk_speed == 0.0 || !f.is_finite() {
        f = 1.0;
    }
    if let Some(ticks) = bow_ticks {
        let drawn = ticks as f32 / 20.0;
        let drawn = if drawn > 1.0 { 1.0 } else { drawn * drawn };
        f *= 1.0 - drawn * 0.15;
    }
    f
}

/// `ActiveRenderInfo.getBlockAtEntityViewpoint` for water: the eye's block,
/// or the one above when the eye is over the liquid's surface.
pub fn eye_in_water(world: &horizon_world_189::World, eye: [f64; 3]) -> bool {
    let [x, y, z] = eye.map(|v| v.floor() as i32);
    let water = |state: horizon_world_189::BlockState| matches!(state.block_id(), 8 | 9);
    let Some(state) = world.block(x, y, z) else {
        return false;
    };
    if !water(state) {
        return false;
    }
    let level = state.metadata();
    let percent = f32::from(if level >= 8 { 0 } else { level } + 1) / 9.0;
    let surface = (y + 1) as f32 - (percent - 0.111_111_11);
    if eye[1] as f32 >= surface {
        return world.block(x, y + 1, z).is_some_and(water);
    }
    true
}

/// `EntityRenderer.getFOVModifier` for the world: the FOV setting times
/// the eased modifier, narrowed while dying and by 60/70 under water.
/// `dynamic` off keeps the setting through sprinting, speed and bows
/// (Dynamic FOV); death and water still change it.
pub fn world_fov(
    setting: f32,
    state: &Tracked,
    partial: f32,
    in_water: bool,
    dynamic: bool,
) -> f32 {
    let modifier = if dynamic {
        lerp(state.fov[0], state.fov[1], partial)
    } else {
        1.0
    };
    let mut fov = setting * modifier;
    if let Some(dead) = state.dead {
        fov /= (1.0 - 500.0 / (dead as f32 + partial + 500.0)) * 2.0 + 1.0;
    }
    if in_water {
        fov = fov * 60.0 / 70.0;
    }
    fov
}

fn same_stack(a: &Item, b: &Item) -> bool {
    a.id == b.id && a.count == b.count && a.damage == b.damage && a.nbt == b.nbt
}

impl Tracked {
    /// `ItemRenderer.updateEquippedItem`, `EntityPlayerSP`'s arm sway and the
    /// player's bobbing state, once per client tick.
    pub fn tick(
        &mut self,
        held: Option<&Item>,
        player: &Player,
        using: Option<u32>,
        alive: bool,
        walk_speed: f32,
    ) {
        // EntityRenderer.updateFovModifierHand.
        let bow = using.filter(|_| held.is_some_and(|item| item.id == 261));
        let target = fov_modifier(player.flying, player.speed.value(), walk_speed, bow);
        self.fov[0] = self.fov[1];
        self.fov[1] = (self.fov[1] + (target - self.fov[1]) * 0.5).clamp(0.1, 1.5);
        self.equip[0] = self.equip[1];
        let changed = match (&self.item, held) {
            (Some(a), Some(b)) => !same_stack(a, b),
            (None, None) => false,
            _ => true,
        };
        let target = if changed { 0.0 } else { 1.0 };
        self.equip[1] += (target - self.equip[1]).clamp(-0.4, 0.4);
        if self.equip[1] < 0.1 {
            self.item = held.cloned();
        }
        self.arm[0] = self.arm[1];
        self.arm[1][0] += (player.pitch - self.arm[1][0]) * 0.5;
        self.arm[1][1] += (player.yaw - self.arm[1][1]) * 0.5;
        self.walked = [player.previous_distance_walked, player.distance_walked];
        self.camera = [player.previous_camera, player.camera];
        self.hurt = self.hurt.saturating_sub(1);
        self.dead = if alive {
            None
        } else {
            Some(self.dead.map_or(0, |ticks| (ticks + 1).min(20)))
        };
        // Starting to use an item re-equips it (`resetEquippedProgress2`).
        if using == Some(0) && self.using.is_none() {
            self.equip[1] = 0.0;
        }
        self.using = using;
    }

    pub fn hurt(&mut self) {
        self.hurt = 10;
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn rotate(degrees: f32, axis: Vec3) -> Mat4 {
    Mat4::from_axis_angle(axis, degrees.to_radians())
}

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// `hurtCameraEffect` then `setupViewBobbing`, applied before the camera
/// orientation (and to the hand). Without `shake` (No Hurt Cam) damage
/// leaves the view still.
pub fn camera_effects(state: &Tracked, partial: f32, bobbing: bool, shake: bool) -> Mat4 {
    let mut m = Mat4::IDENTITY;
    if let Some(dead) = state.dead {
        let time = dead as f32 + partial;
        m *= rotate(40.0 - 8000.0 / (time + 200.0), Z);
    }
    let hurt = f32::from(state.hurt) - partial;
    if shake && hurt >= 0.0 {
        let f = (hurt / 10.0).powi(4) * PI;
        // attackedAtYaw is zero for the local player in 1.8.9.
        m *= rotate(-f.sin() * 14.0, Z);
    }
    if bobbing {
        let walked = -lerp(state.walked[0], state.walked[1], partial);
        let yaw = lerp(state.camera[0][0], state.camera[1][0], partial);
        let pitch = lerp(state.camera[0][1], state.camera[1][1], partial);
        m *= Mat4::from_translation(Vec3::new(
            (walked * PI).sin() * yaw * 0.5,
            -((walked * PI).cos() * yaw).abs(),
            0.0,
        ));
        m *= rotate((walked * PI).sin() * yaw * 3.0, Z);
        m *= rotate(((walked * PI - 0.2).cos() * yaw).abs() * 5.0, X);
        m *= rotate(pitch, X);
    }
    m
}

/// `Item.getItemUseAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UseAction {
    Eat,
    Drink,
    Block,
    Bow,
}

fn use_action(item: &Item) -> Option<UseAction> {
    match item.id {
        267 | 268 | 272 | 276 | 283 => Some(UseAction::Block),
        261 => Some(UseAction::Bow),
        335 => Some(UseAction::Drink),
        373 if item.damage & 16384 == 0 => Some(UseAction::Drink),
        260
        | 282
        | 297
        | 319
        | 320
        | 322
        | 349
        | 350
        | 357
        | 360
        | 363..=367
        | 391..=394
        | 396
        | 400
        | 411..=413
        | 423
        | 424 => Some(UseAction::Eat),
        _ => None,
    }
}

/// `renderItemInFirstPerson`'s item transform: in use, the action's pose
/// with `using_swing` (0 in 1.8, the swing under 1.7 Animations); otherwise
/// the swing and its lunge.
fn item_pose(
    m: Mat4,
    equip: f32,
    swing: f32,
    using_swing: f32,
    used: Option<f32>,
    action: Option<UseAction>,
    block_style: u8,
) -> Mat4 {
    match (used, action) {
        (Some(used), Some(UseAction::Eat | UseAction::Drink)) => {
            transform_item(drink_pose(m, used), equip, using_swing)
        }
        (Some(_), Some(UseAction::Block)) if block_style != 0 => {
            styled_block(block_style, m, equip, using_swing)
        }
        (Some(_), Some(UseAction::Block)) => block_pose(transform_item(m, equip, using_swing)),
        (Some(used), Some(UseAction::Bow)) => bow_pose(transform_item(m, equip, using_swing), used),
        _ => transform_item(swing_lunge(m, swing), equip, swing),
    }
}

/// `transformFirstPersonItem`.
fn transform_item(m: Mat4, equip: f32, swing: f32) -> Mat4 {
    let f = (swing * swing * PI).sin();
    let f1 = (swing.sqrt() * PI).sin();
    m * Mat4::from_translation(Vec3::new(0.56, -0.52, -0.71999997))
        * Mat4::from_translation(Vec3::new(0.0, equip * -0.6, 0.0))
        * rotate(45.0, Y)
        * rotate(f * -20.0, Y)
        * rotate(f1 * -20.0, Z)
        * rotate(f1 * -80.0, X)
        * Mat4::from_scale(Vec3::splat(0.4))
}

/// `doItemUsedTransformations`: the swing's lunge.
fn swing_lunge(m: Mat4, swing: f32) -> Mat4 {
    let root = swing.sqrt() * PI;
    m * Mat4::from_translation(Vec3::new(
        -0.4 * root.sin(),
        0.2 * (root * 2.0).sin(),
        -0.2 * (swing * PI).sin(),
    ))
}

/// The Block Style mod: Bob's own block-hit moves, each driven by the
/// swing while blocking (`using_swing`, which 1.7 Animations keeps).
/// 1 Slide: the blade dips and sweeps down across the body.
/// 2 Push: the guard thrusts forward and back.
/// 3 Tap: a small, quick tap of the blade.
/// 4 Spin: the sword turns a full circle about its length.
/// 5 Low: held lower, the blade nodding down with each hit.
fn styled_block(style: u8, m: Mat4, equip: f32, swing: f32) -> Mat4 {
    let f = (swing.sqrt() * PI).sin();
    match style {
        1 => block_pose(
            transform_item(m, equip, 0.0)
                * Mat4::from_translation(Vec3::new(-0.25 * f, 0.1 * f, 0.0))
                * rotate(f * 28.0, Z)
                * rotate(f * 12.0, X),
        ),
        2 => block_pose(
            transform_item(m, equip, 0.0)
                * Mat4::from_translation(Vec3::new(0.0, 0.04 * f, -0.38 * f)),
        ),
        3 => block_pose(
            transform_item(m, equip, 0.0)
                * Mat4::from_translation(Vec3::new(0.0, 0.07 * f, 0.0))
                * rotate(-f * 16.0, X),
        ),
        4 => block_pose(transform_item(m, equip, 0.0)) * rotate(swing * 360.0, Z),
        _ => block_pose(
            transform_item(m, equip, 0.0)
                * Mat4::from_translation(Vec3::new(0.0, -0.1 - 0.06 * f, 0.05))
                * rotate(-f * 22.0, X),
        ),
    }
}

/// `doBlockTransformations`: the sword held across the body.
fn block_pose(m: Mat4) -> Mat4 {
    m * Mat4::from_translation(Vec3::new(-0.5, 0.2, 0.0))
        * rotate(30.0, Y)
        * rotate(-80.0, X)
        * rotate(60.0, Y)
}

/// `doBowTransformations`; `used` is the ticks drawn plus the partial tick.
fn bow_pose(m: Mat4, used: f32) -> Mat4 {
    let mut m = m
        * rotate(-18.0, Z)
        * rotate(-12.0, Y)
        * rotate(-8.0, X)
        * Mat4::from_translation(Vec3::new(-0.9, 0.2, 0.0));
    let f = used - 1.0;
    let mut f1 = f / 20.0;
    f1 = ((f1 * f1 + f1 * 2.0) / 3.0).min(1.0);
    if f1 > 0.1 {
        let shake = (f - 0.1) * 1.3;
        m *= Mat4::from_translation(Vec3::new(0.0, shake.sin() * (f1 - 0.1) * 0.01, 0.0));
    }
    m * Mat4::from_translation(Vec3::new(0.0, 0.0, f1 * 0.1))
        * Mat4::from_scale(Vec3::new(1.0, 1.0, 1.0 + f1 * 0.2))
}

/// `performDrinking`, for food and drinks (32-tick use).
fn drink_pose(m: Mat4, used: f32) -> Mat4 {
    let left = 32.0 - used + 1.0;
    let fraction = left / 32.0;
    let mut bob = ((left / 4.0 * PI).cos() * 0.1).abs();
    if fraction >= 0.8 {
        bob = 0.0;
    }
    let lift = 1.0 - fraction.powf(27.0);
    m * Mat4::from_translation(Vec3::new(0.0, bob, 0.0))
        * Mat4::from_translation(Vec3::new(lift * 0.6, lift * -0.5, 0.0))
        * rotate(lift * 90.0, Y)
        * rotate(lift * 10.0, X)
        * rotate(lift * 30.0, Z)
}

/// Blocks whose inventory model is a flat sprite rather than a cube.
pub(crate) fn flat_block(id: i16) -> bool {
    matches!(
        id,
        6 | 27
            | 28
            | 30
            | 31
            | 32
            | 37
            | 38
            | 39
            | 40
            | 50
            | 51
            | 55
            | 59
            | 63
            | 65
            | 66
            | 68
            | 69
            | 75
            | 76
            | 83
            | 101
            | 102
            | 104
            | 105
            | 106
            | 111
            | 115
            | 131
            | 132
            | 141
            | 142
            | 157
            | 160
            | 175
    )
}

/// The held stack after its `FIRST_PERSON` camera transform.
fn held_item(
    out: &mut Vec<Vertex>,
    m: Mat4,
    item: &Item,
    registry: &Registry,
    used: Option<f32>,
    cast: bool,
    spin: f32,
) {
    let kind = crate::hand_anim::inspect_kind(item);
    if item.id == 397 {
        crate::head_items::mesh(
            out,
            m * Mat4::from_scale(Vec3::splat(2.0))
                * rotate(-180.0, Y)
                * Mat4::from_scale(Vec3::splat(0.55)),
            item,
        );
        return;
    }
    if (1..198).contains(&item.id) && !flat_block(item.id) {
        // `ItemRenderer.renderItem` doubles 3D models, block item models
        // carry no first-person transform except these few, and
        // `RenderItem.renderItem` halves every model.
        let display = match item.id {
            // Fence gates: rotation [0, 90, 0].
            107 | 183..=187 => rotate(90.0, Y),
            // Carpets and snow layers: translation [0, 5.25, 0].
            78 | 171 => Mat4::from_translation(Vec3::new(0.0, 5.25 / 16.0, 0.0)),
            // Trapdoors and daylight sensors: translation [0, 5, 0].
            96 | 151 | 167 | 178 => Mat4::from_translation(Vec3::new(0.0, 5.0 / 16.0, 0.0)),
            _ => Mat4::IDENTITY,
        };
        let m = m
            * Mat4::from_scale(Vec3::splat(2.0))
            * display
            * Mat4::from_scale(Vec3::splat(0.5))
            * crate::hand_anim::spin(kind, spin, false);
        registry.held_block(out, item, m);
        return;
    }
    generated_item(
        out,
        m * first_person_generated(item.id) * crate::hand_anim::spin(kind, spin, true),
        item,
        registry,
        used,
        cast,
    );
}

/// A generated (flat) item in first person, from its model's origin:
/// `RenderItem.preTransform` doubles models that are not 3D, then the
/// display transform (rotation [0, -135, 25], or [0, 45, 25] for the
/// fishing rod and carrot on a stick; translation [0, 4, 2] / 16; scale
/// 1.7), then `RenderItem.renderItem`'s half scale and -0.5 offset.
fn first_person_generated(id: i16) -> Mat4 {
    let yaw = if matches!(id, 346 | 398) {
        45.0
    } else {
        -135.0
    };
    Mat4::from_scale(Vec3::splat(2.0))
        * Mat4::from_translation(Vec3::new(0.0, 0.25, 0.125))
        * rotate(yaw, Y)
        * rotate(25.0, Z)
        * Mat4::from_scale(Vec3::splat(1.7 * 0.5))
        * Mat4::from_translation(Vec3::splat(-0.5))
}

/// A generated item model's layers (bow pulling, the cast fishing rod,
/// potion and leather tints) in model space, 0 to 1 on each axis. `cast`:
/// the holder's bobber is out (`RenderItem` swaps in `fishing_rod_cast`).
fn generated_item(
    out: &mut Vec<Vertex>,
    m: Mat4,
    item: &Item,
    registry: &Registry,
    used: Option<f32>,
    cast: bool,
) {
    let sprite = |name| registry.sprite(name);
    let tint = |color: u32| {
        let [r, g, b, _] = crate::ui::argb(color | 0xFF00_0000);
        [r, g, b]
    };
    // At most two layers, drawn in order; no allocation per held item.
    let single = |layer| [(layer, [1.0; 3]), (None, [1.0; 3])];
    let layers: [(Option<u32>, [f32; 3]); 2] = match item.id {
        346 if cast => single(sprite("fishing_rod_cast")),
        261 => {
            let pulling = used.map(|t| t as u32).and_then(|t| match t {
                18.. => sprite("bow_pulling_2"),
                14..=17 => sprite("bow_pulling_1"),
                1..=13 => sprite("bow_pulling_0"),
                _ => None,
            });
            single(pulling.or_else(|| registry.item_layer(item)))
        }
        373 => [
            (
                sprite("potion_overlay"),
                tint(crate::tooltip::potion_color(item)),
            ),
            (
                sprite(if item.damage & 16384 != 0 {
                    "potion_bottle_splash"
                } else {
                    "potion_bottle_drinkable"
                }),
                [1.0; 3],
            ),
        ],
        298..=301 => {
            let index = (item.id - 298) as usize;
            [
                (
                    sprite(
                        [
                            "leather_helmet",
                            "leather_chestplate",
                            "leather_leggings",
                            "leather_boots",
                        ][index],
                    ),
                    tint(crate::tooltip::leather_color(item)),
                ),
                (
                    sprite(
                        [
                            "leather_helmet_overlay",
                            "leather_chestplate_overlay",
                            "leather_leggings_overlay",
                            "leather_boots_overlay",
                        ][index],
                    ),
                    [1.0; 3],
                ),
            ]
        }
        _ => single(registry.item_layer(item)),
    };
    for (layer, color) in layers {
        if let Some(layer) = layer {
            registry.item_mesh(out, layer, m, color);
        }
    }
}

/// An item model's `display` transform: translation in pixels, then yaw,
/// pitch and roll in degrees, then scale (`ItemTransformVec3f.apply`).
fn display(rotation: [f32; 3], translation: [f32; 3], scale: f32) -> Mat4 {
    Mat4::from_translation(Vec3::from(translation) / 16.0)
        * rotate(rotation[1], Y)
        * rotate(rotation[0], X)
        * rotate(rotation[2], Z)
        * Mat4::from_scale(Vec3::splat(scale))
}

/// The `THIRD_PERSON` display of the 1.8.9 item models, by item.
fn third_person_display(item: &Item) -> Mat4 {
    if item.id == 397 {
        return display([180.0, -45.0, 0.0], [0.0, 1.0, -2.5], 0.25);
    }

    if (1..198).contains(&item.id) && !flat_block(item.id) {
        let (rotation, translation) = match item.id {
            // Carpets, trapdoors, daylight sensors and snow layers.
            78 | 96 | 151 | 167 | 171 | 178 => ([10.0, -45.0, 170.0], [0.0, 0.25, -2.75]),
            85 | 113 | 188..=192 => ([0.0, 0.0, 180.0], [0.0, 1.5, -2.75]),
            107 | 183..=187 => ([0.0, -90.0, 170.0], [0.0, 1.5, -2.75]),
            145 => ([10.0, -45.0, 170.0], [0.25, 1.5, -2.5]),
            77 | 143 => ([10.0, -45.0, 170.0], [0.0, 1.0, -1.75]),
            // Chests are drawn by their block entity renderer: no display.
            54 | 130 | 146 => return Mat4::IDENTITY,
            _ => ([10.0, -45.0, 170.0], [0.0, 1.5, -2.75]),
        };
        return display(rotation, translation, 0.375);
    }
    let flat = |z: f32| display([-90.0, 0.0, 0.0], [0.0, 1.0, z], 0.55);
    match (item.id, item.damage) {
        // Tools, swords, sticks and bones are held like a handle.
        (256..=258 | 267..=280 | 283..=286 | 290..=294 | 352, _) => {
            display([0.0, 90.0, -35.0], [0.0, 1.25, -3.5], 0.85)
        }
        (369, _) => display([0.0, 90.0, -35.0], [0.0, 0.75, -3.5], 0.85),
        (346 | 398, _) => display([180.0, 90.0, -35.0], [0.0, 0.0, -3.5], 0.85),
        (261, _) => display([5.0, 80.0, -45.0], [0.75, 0.0, 0.25], 1.0),
        (281 | 282 | 295 | 301 | 305 | 309 | 313 | 317 | 361 | 362 | 372 | 413, _)
        | (351, 5 | 8 | 9 | 12 | 13) => flat(-2.5),
        (298 | 302 | 306 | 310 | 314 | 370 | 414, _) => flat(-2.25),
        (371, _) => flat(-2.0),
        _ => flat(-3.0),
    }
}

/// `LayerHeldItem` from the arm's item point (`postRenderArm` then
/// (-1, 7, 1) pixels), in block units: what another player holds.
/// `used` is how long they have been using it, for the bow.
pub(crate) fn third_person(
    out: &mut Vec<Vertex>,
    mut m: Mat4,
    item: &Item,
    registry: &Registry,
    sneaking: bool,
    used: Option<f32>,
    cast: bool,
) {
    let block = (1..198).contains(&item.id) && !flat_block(item.id);
    if matches!(item.id, 54 | 130 | 146) {
        // Render type 2 (chests).
        m *= Mat4::from_translation(Vec3::new(0.0, 0.1875, -0.3125))
            * rotate(20.0, X)
            * rotate(45.0, Y)
            * Mat4::from_scale(Vec3::new(-0.375, -0.375, 0.375));
    }
    if sneaking {
        m *= Mat4::from_translation(Vec3::new(0.0, 0.203125, 0.0));
    }
    // Every held item is doubled once: 3D (block) models by
    // `ItemRenderer.renderItem`, flat ones by `RenderItem.preTransform`.
    m *= Mat4::from_scale(Vec3::splat(2.0));
    m *= third_person_display(item);
    if item.id == 397 {
        crate::head_items::mesh(out, m, item);
        return;
    }
    m *= Mat4::from_scale(Vec3::splat(0.5));
    if block {
        registry.held_block(out, item, m);
    } else {
        generated_item(
            out,
            m * Mat4::from_translation(Vec3::splat(-0.5)),
            item,
            registry,
            used,
            cast,
        );
    }
}

/// `renderPlayerArm` with `RenderPlayer.renderRightArm`.
fn arm(
    out: &mut Vec<Vertex>,
    m: Mat4,
    equip: f32,
    swing: f32,
    skin: u32,
    slim: bool,
    sleeve: bool,
) {
    let root = swing.sqrt() * PI;
    let m =
        m * Mat4::from_translation(Vec3::new(
            -0.3 * root.sin(),
            0.4 * (root * 2.0).sin(),
            -0.4 * (swing * PI).sin(),
        )) * Mat4::from_translation(Vec3::new(0.64000005, -0.6, -0.71999997))
            * Mat4::from_translation(Vec3::new(0.0, equip * -0.6, 0.0))
            * rotate(45.0, Y)
            * rotate(root.sin() * 70.0, Y)
            * rotate((swing * swing * PI).sin() * -20.0, Z)
            * Mat4::from_translation(Vec3::new(-1.0, 3.6, 3.5))
            * rotate(120.0, Z)
            * rotate(200.0, X)
            * rotate(-135.0, Y)
            * Mat4::from_translation(Vec3::new(5.6, 0.0, 0.0));
    crate::models::first_person_arm(out, m, skin, slim, sleeve);
}

/// `ItemRenderer.renderFireInFirstPerson`: two quads of the fire sprite at
/// z -0.5 in view space, nudged 0.24 to either side, 0.3 down and turned 10
/// degrees inward, at alpha 0.9, drawn over the hand. Low Fire lowers them a
/// further `drop`.
pub fn fire_overlay(
    out: &mut Vec<Vertex>,
    sprite: crate::terrain::FireSprite,
    tick: u64,
    drop: f32,
) {
    let [u0, v0, u1, v1] = sprite.frame(tick);
    for i in 0..2 {
        let side = (i * 2 - 1) as f32;
        let m = Mat4::from_translation(Vec3::new(-side * 0.24, -0.3 - drop, 0.0))
            * rotate(side * 10.0, Y);
        // pos(f5, f7, f9).tex(f2, f4) ...: the sprite mirrored left-right.
        let corners = [
            ([-0.5, -0.5], [u1, v1]),
            ([0.5, -0.5], [u0, v1]),
            ([0.5, 0.5], [u0, v0]),
            ([-0.5, 0.5], [u1, v0]),
        ];
        for k in [0, 1, 2, 0, 2, 3] {
            let ([x, y], uv) = corners[k];
            out.push(Vertex {
                position: m.transform_point3(Vec3::new(x, y, -0.5)).to_array(),
                uv,
                layer: sprite.layer,
                color: [1.0; 3],
                hurt: 0.9,
            });
        }
    }
}

/// What the window knows this frame about the local player.
pub struct Frame<'a> {
    pub state: &'a Tracked,
    pub partial: f32,
    /// Arm swing progress, 0 to 1.
    pub swing: f32,
    pub skin: u32,
    pub slim: bool,
    pub sleeve: bool,
    pub invisible: bool,
    pub bobbing: bool,
    /// Damage tilts the hand (off with No Hurt Cam).
    pub hurt_shake: bool,
    /// 1.7 Animations: blocking, eating, drinking and drawing a bow keep
    /// the swing, as 1.7's `transformFirstPersonItem(f, f1)` did where 1.8
    /// passes 0 (block-hitting shows).
    pub old_animations: bool,
    /// The camera's pitch and yaw this frame.
    pub look: [f32; 2],
    /// The local player's bobber is out.
    pub cast: bool,
    /// Milliseconds of the system clock, for the enchantment glint.
    pub millis: u64,
    /// Held Item Size: 1 is vanilla.
    pub item_scale: f32,
    /// Seconds into Item Inspect, while it plays.
    pub inspect: Option<f32>,
    /// The Swing Style mod.
    pub swing_style: crate::hand_anim::SwingStyle,
    /// The Block Style mod (0 vanilla).
    pub block_style: u8,
    /// Captures only: block-hitting, this far into the swing.
    pub smoke_block: Option<f32>,
    /// A just-dropped stack flying out of the hand, and seconds since.
    pub thrown: Option<(&'a Item, f32)>,
}

/// The first-person hand and held item in view space.
pub fn draw(
    out: &mut Vec<Vertex>,
    glint: &mut Vec<Vertex>,
    frame: &Frame<'_>,
    registry: &Registry,
) {
    let state = frame.state;
    let t = frame.partial;
    let equip = 1.0 - lerp(state.equip[0], state.equip[1], t);
    // rotateWithPlayerRotations: the arm lags the look.
    let [pitch, yaw] = frame.look;
    let arm_pitch = lerp(state.arm[0][0], state.arm[1][0], t);
    let arm_yaw = lerp(state.arm[0][1], state.arm[1][1], t);
    let mut m = camera_effects(state, t, frame.bobbing, frame.hurt_shake)
        * rotate((pitch - arm_pitch) * 0.1, X)
        * rotate((yaw - arm_yaw) * 0.1, Y);
    let used = frame
        .smoke_block
        .map(|_| 3.0)
        .or(state.using.map(|ticks| ticks as f32 + t));
    let using_swing = match frame.smoke_block {
        Some(swing) => swing,
        None if frame.old_animations => frame.swing,
        None => 0.0,
    };
    if let Some((thrown, seconds)) = frame.thrown
        && let Some((flight, tumble)) = crate::hand_anim::throw_pose(seconds)
    {
        let at = item_pose(m * flight, 0.0, 0.0, 0.0, None, None, 0)
            * Mat4::from_scale(Vec3::splat(frame.item_scale));
        held_item(out, at, thrown, registry, None, false, tumble);
    }
    match &state.item {
        Some(item) => {
            let action = use_action(item);
            let kind = crate::hand_anim::inspect_kind(item);
            let inspect_at = frame.inspect.filter(|_| used.is_none());
            let inspect = inspect_at.and_then(|s| crate::hand_anim::inspect_pose(kind, s));
            let (pre, swing, spin) = match inspect {
                Some((view, spin)) => (view, 0.0, spin),
                None if used.is_none() => {
                    crate::hand_anim::styled_swing(frame.swing_style, frame.swing)
                }
                None => (Mat4::IDENTITY, frame.swing, 0.0),
            };
            m = item_pose(
                m * pre,
                equip,
                swing,
                using_swing,
                used,
                action,
                frame.block_style,
            ) * Mat4::from_scale(Vec3::splat(frame.item_scale));
            let start = out.len();
            held_item(out, m, item, registry, used, frame.cast, spin);
            if let Some(layer) = registry
                .sprite("enchanted_item_glint")
                .filter(|_| item.id != 397 && crate::models::has_glint(item))
            {
                for _ in 0..crate::models::glint_passes(item) {
                    crate::models::item_glint(glint, &out[start..], layer, frame.millis);
                }
                if let Some(progress) =
                    inspect_at.and_then(|s| crate::hand_anim::inspect_sweep(kind, s))
                {
                    crate::models::inspect_glint(glint, &out[start..], layer, progress);
                }
            }
        }
        None if !frame.invisible => {
            arm(
                out,
                m,
                equip,
                frame.swing,
                frame.skin,
                frame.slim,
                frame.sleeve,
            );
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_animations_keep_the_swing_while_blocking() {
        let block = Some(UseAction::Block);
        let pose =
            |using_swing| item_pose(Mat4::IDENTITY, 0.0, 0.5, using_swing, Some(3.0), block, 0);
        // 1.8 ignores the swing while blocking; 1.7 Animations shows it.
        assert!(pose(0.0).abs_diff_eq(
            item_pose(Mat4::IDENTITY, 0.0, 0.9, 0.0, Some(3.0), block, 0),
            1e-6
        ));
        assert!(!pose(0.5).abs_diff_eq(pose(0.0), 1e-3));
        // Not in use: the swing and its lunge, whatever the setting.
        let idle = item_pose(Mat4::IDENTITY, 0.0, 0.5, 0.0, None, block, 0);
        // Every Block Style moves with the block-hit and rests where vanilla
        // does once the swing is over.
        for style in 1..=5 {
            let rest = item_pose(Mat4::IDENTITY, 0.0, 0.5, 0.0, Some(3.0), block, style);
            let hit = item_pose(Mat4::IDENTITY, 0.0, 0.5, 0.4, Some(3.0), block, style);
            assert!(rest.is_finite() && hit.is_finite());
            assert!(!hit.abs_diff_eq(rest, 1e-3), "style {style} does not move");
        }
        assert!(idle.abs_diff_eq(
            transform_item(swing_lunge(Mat4::IDENTITY, 0.5), 0.0, 0.5),
            1e-6
        ));
    }

    #[test]
    fn fire_overlay_matches_render_fire_in_first_person() {
        let sprite = crate::terrain::FireSprite {
            layer: 7,
            frames: 32,
            per_row: 8,
            side: 16,
        };
        // One frame a tick, wrapping after 32; frame 33 is the second cell.
        let s = crate::models::LAYER_SIZE as f32;
        assert_eq!(sprite.frame(33), [16.0 / s, 0.0, 32.0 / s, 16.0 / s]);
        assert_eq!(sprite.frame(9)[1], 16.0 / s);
        let mut out = Vec::new();
        fire_overlay(&mut out, sprite, 0, 0.0);
        assert_eq!(out.len(), 12);
        assert!(out.iter().all(|v| v.layer == 7 && v.hurt == 0.9));
        // The first quad is nudged right 0.24 and turned 10 degrees, which
        // carries its centre (0.5 in front) a further 0.5 sin 10 right; both
        // sit 0.3 low.
        let centre = |q: &[Vertex]| {
            let n = q.len() as f32;
            q.iter().fold([0.0f32; 3], |a, v| {
                std::array::from_fn(|i| a[i] + v.position[i] / n)
            })
        };
        let [x, y, z] = centre(&out[..6]);
        let side = 0.24 + 0.5 * 10f32.to_radians().sin();
        assert!((x - side).abs() < 1e-3 && (y + 0.3).abs() < 1e-4 && (z + 0.5).abs() < 0.01);
        assert!((centre(&out[6..])[0] + side).abs() < 1e-3);
        // The sprite is mirrored: the left corner takes the right edge.
        assert_eq!(out[0].uv, [16.0 / s, 16.0 / s]);
        // Low Fire lowers both.
        let mut low = Vec::new();
        fire_overlay(&mut low, sprite, 0, 0.15);
        assert!((centre(&low[..6])[1] + 0.45).abs() < 1e-4);
    }

    #[test]
    fn equip_progress_dips_and_returns_like_update_equipped_item() {
        let player = Player::default();
        let sword = Item {
            id: 276,
            count: 1,
            damage: 0,
            nbt: None,
        };
        let mut state = Tracked {
            equip: [1.0; 2],
            ..Tracked::default()
        };
        state.tick(Some(&sword), &player, None, true, 0.1);
        // A new stack lowers the hand 0.4 per tick before swapping.
        assert!((state.equip[1] - 0.6).abs() < 1e-6);
        state.tick(Some(&sword), &player, None, true, 0.1);
        state.tick(Some(&sword), &player, None, true, 0.1);
        assert_eq!(state.item.as_ref().map(|i| i.id), Some(276));
        // Then it rises 0.4 per tick back to fully equipped.
        for _ in 0..3 {
            state.tick(Some(&sword), &player, None, true, 0.1);
        }
        assert!((state.equip[1] - 1.0).abs() < 1e-6);
        // Starting to block re-equips once.
        state.tick(Some(&sword), &player, Some(0), true, 0.1);
        assert_eq!(state.equip[1], 0.0);
        state.hurt();
        state.tick(Some(&sword), &player, Some(1), true, 0.1);
        assert_eq!(state.hurt, 9);
        assert_eq!(use_action(&sword), Some(UseAction::Block));
    }

    #[test]
    fn flat_items_in_first_person_are_doubled_like_pre_transform() {
        let m = first_person_generated(276);
        // The model's centre lands at twice the display translation.
        let centre = m.transform_point3(Vec3::splat(0.5));
        assert!(
            centre.abs_diff_eq(Vec3::new(0.0, 0.5, 0.25), 1e-6),
            "{centre}"
        );
        // Its 1x1 sprite spans 2 x 1.7 x 0.5 = 1.7 units on a side.
        let side = m.transform_vector3(Vec3::X).length();
        assert!((side - 1.7).abs() < 1e-5, "{side}");
        let rod = first_person_generated(346);
        assert!((rod.transform_vector3(Vec3::Y).length() - 1.7).abs() < 1e-5);
    }

    #[test]
    fn fov_widens_for_sprint_speed_and_flight_and_narrows_for_bows() {
        assert_eq!(fov_modifier(false, 0.1, 0.1, None), 1.0);
        // Sprinting multiplies speed by 1.3: (1.3 + 1) / 2.
        assert!((fov_modifier(false, 0.13, 0.1, None) - 1.15).abs() < 1e-6);
        assert!((fov_modifier(true, 0.1, 0.1, None) - 1.1).abs() < 1e-6);
        assert_eq!(fov_modifier(false, 0.13, 0.0, None), 1.0);
        // A fully drawn bow (20 ticks) narrows by 15%; ten ticks by 3.75%.
        assert!((fov_modifier(false, 0.1, 0.1, Some(20)) - 0.85).abs() < 1e-6);
        assert!((fov_modifier(false, 0.1, 0.1, Some(10)) - 0.9625).abs() < 1e-6);
        // The hand eases halfway each tick and the world FOV interpolates.
        let mut state = Tracked {
            fov: [1.0; 2],
            ..Tracked::default()
        };
        let mut player = Player::default();
        player.speed.apply(horizon_physics_189::player::Modifier {
            uuid: horizon_physics_189::player::SPRINT_UUID,
            amount: 0.3,
            operation: 2,
        });
        state.tick(None, &player, None, true, 0.1);
        assert!((state.fov[1] - 1.075).abs() < 1e-6);
        assert!((world_fov(70.0, &state, 0.5, false, true) - 70.0 * 1.0375).abs() < 1e-4);
        assert!((world_fov(70.0, &state, 1.0, true, true) - 1.075 * 60.0).abs() < 1e-4);
        // Dynamic FOV off: the setting, still narrowed under water.
        assert_eq!(world_fov(70.0, &state, 0.5, false, false), 70.0);
        assert!((world_fov(70.0, &state, 1.0, true, false) - 60.0).abs() < 1e-4);
    }

    #[test]
    fn the_eye_is_under_water_below_the_surface_only() {
        use horizon_world_189::{BlockState, ColumnData, ColumnUpdate, World};
        let mut world = World::default();
        world.apply(ColumnUpdate::Data {
            x: 0,
            z: 0,
            full: true,
            data: Box::new(ColumnData {
                sections: Default::default(),
                biomes: None,
            }),
        });
        assert!(!eye_in_water(&world, [0.5, 1.5, 0.5]));
        // Still water (level 0): its surface sits 1/9 - 1/9 = 0 below the top.
        world.set_block(0, 1, 0, BlockState(9 << 4));
        assert!(eye_in_water(&world, [0.5, 1.5, 0.5]));
        assert!(eye_in_water(&world, [0.5, 1.99, 0.5]));
        assert!(!eye_in_water(&world, [0.5, 2.0, 0.5]));
        // Flowing water at level 7 is shallow: above its surface is air.
        world.set_block(0, 1, 0, BlockState((8 << 4) | 7));
        assert!(eye_in_water(&world, [0.5, 1.05, 0.5]));
        assert!(!eye_in_water(&world, [0.5, 1.5, 0.5]));
        assert!(!eye_in_water(&world, [40.5, 1.5, 0.5]), "unloaded");
    }

    #[test]
    fn hurt_tilt_peaks_and_bobbing_is_still_on_the_spot() {
        let mut state = Tracked {
            hurt: 10,
            ..Tracked::default()
        };
        assert!(camera_effects(&state, 0.0, true, true).abs_diff_eq(Mat4::IDENTITY, 1e-5));
        state.hurt = 8;
        let tilted = camera_effects(&state, 0.0, true, true);
        assert!(tilted.x_axis.y.abs() > 0.1, "roll about Z");
        state.hurt = 0;
        state.camera = [[0.1, 0.0]; 2];
        state.walked = [0.5; 2];
        let bob = camera_effects(&state, 0.0, true, true);
        assert_ne!(bob, Mat4::IDENTITY);
        assert_eq!(camera_effects(&state, 0.0, false, true), Mat4::IDENTITY);
    }
}
