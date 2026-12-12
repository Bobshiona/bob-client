//! Entity and block-entity geometry from vanilla 1.8.9 model definitions.
//! `ModelBox` keeps its six-quad UV layout and each renderer its matrix chain;
//! quads are re-wound outward after transformation so back-face culling holds
//! under the renderers' mirroring scales. Textures live in 128-pixel layers of
//! a separate array, placed at the top-left, so UVs are pixel / 128.
use crate::terrain::Vertex;
use glam::{Mat4, Quat, Vec3};
use horizon_world_189::entities::{Entity, Kind};
use std::f32::consts::PI;

#[path = "missing_mobs.rs"]
mod missing;
#[path = "mob_models.rs"]
mod mobs;

pub const LAYER_SIZE: u32 = 128;

/// Entity texture layers, in upload order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Texture {
    White,
    Steve,
    Alex,
    Chest,
    Trapped,
    Ender,
    ChestDouble,
    TrappedDouble,
    Sign,
    Skeleton,
    WitherSkeleton,
    Zombie,
    Creeper,
    Banner,
    Font,
    Leather1,
    Leather2,
    Chain1,
    Chain2,
    Iron1,
    Iron2,
    Diamond1,
    Diamond2,
    Gold1,
    Gold2,
    WoodSword,
    StoneSword,
    IronSword,
    DiamondSword,
    GoldSword,
    Bow,
    CreeperMob,
    Pig,
    Cow,
    Villager,
    Sheep,
    Wool,
    Chicken,
    Spider,
    CaveSpider,
    Slime,
    Enderman,
    Wolf,
    WolfTame,
    WolfAngry,
    Arrow,
    Particles,
    ExperienceOrb,
    Explosion,
    Sun,
    Moon,
    ArmorStand,
    Pigman,
    Witch,
    IronGolem,
    Blaze,
    Mooshroom,
    Snowman,
    Squid,
    Ocelot,
    CatBlack,
    CatRed,
    CatSiamese,
    RabbitBrown,
    RabbitWhite,
    RabbitBlack,
    RabbitSplotched,
    RabbitGold,
    RabbitSalt,
    RabbitToast,
    RabbitKiller,
    HorseWhite,
    HorseCreamy,
    HorseChestnut,
    HorseBrown,
    HorseBlack,
    HorseGray,
    HorseDarkBrown,
    Donkey,
    Mule,
    HorseZombie,
    HorseSkeleton,
    HorseMarkWhite,
    HorseMarkField,
    HorseMarkDots,
    HorseMarkBlackDots,
    HorseIron,
    HorseGold,
    HorseDiamond,
    Painting00,
    Painting10,
    Painting01,
    Painting11,
    MapIcons,
    Boat,
    Minecart,
}

/// Owned-jar paths for every layer after the generated white one.
pub const SOURCES: [&str; 95] = [
    "minecraft:entity/steve",
    "minecraft:entity/alex",
    "minecraft:entity/chest/normal",
    "minecraft:entity/chest/trapped",
    "minecraft:entity/chest/ender",
    "minecraft:entity/chest/normal_double",
    "minecraft:entity/chest/trapped_double",
    "minecraft:entity/sign",
    "minecraft:entity/skeleton/skeleton",
    "minecraft:entity/skeleton/wither_skeleton",
    "minecraft:entity/zombie/zombie",
    "minecraft:entity/creeper/creeper",
    "minecraft:entity/banner_base",
    "minecraft:font/ascii",
    "minecraft:models/armor/leather_layer_1",
    "minecraft:models/armor/leather_layer_2",
    "minecraft:models/armor/chainmail_layer_1",
    "minecraft:models/armor/chainmail_layer_2",
    "minecraft:models/armor/iron_layer_1",
    "minecraft:models/armor/iron_layer_2",
    "minecraft:models/armor/diamond_layer_1",
    "minecraft:models/armor/diamond_layer_2",
    "minecraft:models/armor/gold_layer_1",
    "minecraft:models/armor/gold_layer_2",
    "minecraft:items/wood_sword",
    "minecraft:items/stone_sword",
    "minecraft:items/iron_sword",
    "minecraft:items/diamond_sword",
    "minecraft:items/gold_sword",
    "minecraft:items/bow_standby",
    "minecraft:entity/creeper/creeper",
    "minecraft:entity/pig/pig",
    "minecraft:entity/cow/cow",
    "minecraft:entity/villager/villager",
    "minecraft:entity/sheep/sheep",
    "minecraft:entity/sheep/sheep_fur",
    "minecraft:entity/chicken",
    "minecraft:entity/spider/spider",
    "minecraft:entity/spider/cave_spider",
    "minecraft:entity/slime/slime",
    "minecraft:entity/enderman/enderman",
    "minecraft:entity/wolf/wolf",
    "minecraft:entity/wolf/wolf_tame",
    "minecraft:entity/wolf/wolf_angry",
    "minecraft:entity/arrow",
    "minecraft:particle/particles",
    "minecraft:entity/experience_orb",
    "minecraft:entity/explosion",
    "minecraft:environment/sun",
    "minecraft:environment/moon_phases",
    "minecraft:entity/armorstand/wood",
    "minecraft:entity/zombie_pigman",
    "minecraft:entity/witch",
    "minecraft:entity/iron_golem",
    "minecraft:entity/blaze",
    "minecraft:entity/cow/mooshroom",
    "minecraft:entity/snowman",
    "minecraft:entity/squid",
    "minecraft:entity/cat/ocelot",
    "minecraft:entity/cat/black",
    "minecraft:entity/cat/red",
    "minecraft:entity/cat/siamese",
    "minecraft:entity/rabbit/brown",
    "minecraft:entity/rabbit/white",
    "minecraft:entity/rabbit/black",
    "minecraft:entity/rabbit/white_splotched",
    "minecraft:entity/rabbit/gold",
    "minecraft:entity/rabbit/salt",
    "minecraft:entity/rabbit/toast",
    "minecraft:entity/rabbit/caerbannog",
    "minecraft:entity/horse/horse_white",
    "minecraft:entity/horse/horse_creamy",
    "minecraft:entity/horse/horse_chestnut",
    "minecraft:entity/horse/horse_brown",
    "minecraft:entity/horse/horse_black",
    "minecraft:entity/horse/horse_gray",
    "minecraft:entity/horse/horse_darkbrown",
    "minecraft:entity/horse/donkey",
    "minecraft:entity/horse/mule",
    "minecraft:entity/horse/horse_zombie",
    "minecraft:entity/horse/horse_skeleton",
    "minecraft:entity/horse/horse_markings_white",
    "minecraft:entity/horse/horse_markings_whitefield",
    "minecraft:entity/horse/horse_markings_whitedots",
    "minecraft:entity/horse/horse_markings_blackdots",
    "minecraft:entity/horse/armor/horse_armor_iron",
    "minecraft:entity/horse/armor/horse_armor_gold",
    "minecraft:entity/horse/armor/horse_armor_diamond",
    "minecraft:painting/paintings_kristoffer_zetterstrand",
    "minecraft:painting/paintings_kristoffer_zetterstrand",
    "minecraft:painting/paintings_kristoffer_zetterstrand",
    "minecraft:painting/paintings_kristoffer_zetterstrand",
    "minecraft:map/map_icons",
    "minecraft:entity/boat",
    "minecraft:entity/minecart",
];

impl From<Texture> for u32 {
    fn from(texture: Texture) -> Self {
        texture as u32
    }
}

/// One box of a vanilla model: texture offset, origin, integer size, inflation.
#[derive(Clone, Copy)]
struct Cuboid {
    u: f32,
    v: f32,
    origin: [f32; 3],
    size: [u8; 3],
    inflate: f32,
    mirror: bool,
}

const fn cuboid(u: f32, v: f32, origin: [f32; 3], size: [u8; 3]) -> Cuboid {
    Cuboid {
        u,
        v,
        origin,
        size,
        inflate: 0.0,
        mirror: false,
    }
}

impl Cuboid {
    const fn inflated(mut self, inflate: f32) -> Self {
        self.inflate = inflate;
        self
    }
}

/// `ModelRenderer` transform: rotation point, then Z, Y, X rotations.
fn part(base: Mat4, point: [f32; 3], rotation: [f32; 3]) -> Mat4 {
    base * Mat4::from_translation(Vec3::from(point) / 16.0)
        * Mat4::from_rotation_z(rotation[2])
        * Mat4::from_rotation_y(rotation[1])
        * Mat4::from_rotation_x(rotation[0])
        * Mat4::from_scale(Vec3::splat(1.0 / 16.0))
}

/// A face's light by its direction, as model boxes shade.
pub fn face_light(normal: Vec3) -> f32 {
    shade(normal)
}

fn shade(normal: Vec3) -> f32 {
    if normal.y > 0.5 {
        1.0
    } else if normal.y < -0.5 {
        0.5
    } else if normal.z.abs() > normal.x.abs() {
        0.8
    } else {
        0.6
    }
}

/// Cache only local box geometry. Pose, texture, tint, lighting and winding
/// are evaluated at emission, including inventory/first-person transforms.
struct BoxGeometry {
    corners: [Vec3; 8],
    centre: Vec3,
    faces: [BoxFace; 6],
}

struct BoxFace {
    corners: [usize; 4],
    uv: [[f32; 2]; 4],
}

impl BoxGeometry {
    fn new(cube: Cuboid) -> Self {
        let [dx, dy, dz] = cube.size.map(f32::from);
        let [mut x, mut y, mut z] = cube.origin;
        let (mut x2, mut y2, mut z2) = (x + dx, y + dy, z + dz);
        x -= cube.inflate;
        y -= cube.inflate;
        z -= cube.inflate;
        x2 += cube.inflate;
        y2 += cube.inflate;
        z2 += cube.inflate;
        if cube.mirror {
            std::mem::swap(&mut x, &mut x2);
        }
        let v7 = [x, y, z];
        let v0 = [x2, y, z];
        let v1 = [x2, y2, z];
        let v2 = [x, y2, z];
        let v3 = [x, y, z2];
        let v4 = [x2, y, z2];
        let v5 = [x2, y2, z2];
        let v6 = [x, y2, z2];
        let corners = [v0, v1, v2, v3, v4, v5, v6, v7].map(Vec3::from);
        let (u, v) = (cube.u, cube.v);
        let faces = [
            (
                [4, 0, 1, 5],
                u + dz + dx,
                v + dz,
                u + dz + dx + dz,
                v + dz + dy,
            ),
            ([7, 3, 6, 2], u, v + dz, u + dz, v + dz + dy),
            ([4, 3, 7, 0], u + dz, v, u + dz + dx, v + dz),
            ([1, 2, 6, 5], u + dz + dx, v + dz, u + dz + dx + dx, v),
            ([0, 7, 2, 1], u + dz, v + dz, u + dz + dx, v + dz + dy),
            (
                [3, 4, 5, 6],
                u + dz + dx + dz,
                v + dz,
                u + dz + dx + dz + dx,
                v + dz + dy,
            ),
        ];
        let scale = 1.0 / LAYER_SIZE as f32;
        Self {
            corners,
            centre: Vec3::new((x + x2) / 2.0, (y + y2) / 2.0, (z + z2) / 2.0),
            faces: faces.map(|(indices, u1, v1, u2, v2)| BoxFace {
                corners: indices,
                uv: [[u2, v1], [u1, v1], [u1, v2], [u2, v2]].map(|[a, b]| [a * scale, b * scale]),
            }),
        }
    }

    fn emit(&self, out: &mut Vec<Vertex>, matrix: Mat4, layer: u32, tint: [f32; 3]) {
        // Each corner is shared by three faces: transform it once.
        let corners = self.corners.map(|corner| matrix.transform_point3(corner));
        let centre = matrix.transform_point3(self.centre);
        out.reserve(36);
        for face in &self.faces {
            let points = face.corners.map(|index| corners[index]);
            let normal = (points[1] - points[0]).cross(points[2] - points[0]);
            if normal.length_squared() == 0.0 {
                continue;
            }
            let normal = normal.normalize();
            let middle = (points[0] + points[2]) * 0.5;
            // Recompute after transformation for mirrored and flat boxes.
            let outward = normal.dot(middle - centre) >= 0.0;
            let order = if outward {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            let facing = if outward { normal } else { -normal };
            let light = shade(facing);
            let color = tint.map(|channel| channel * light);
            out.extend(order.map(|index| Vertex {
                position: points[index].to_array(),
                uv: face.uv[index],
                layer,
                color,
                hurt: 0.0,
            }));
        }
    }
}

// A fixed limit per rendering thread, independent of entity count/lifetime.
// Once full, uncommon boxes use the identical uncached path. No eviction or
// frame-wide invalidation is needed: all geometry inputs are in the key.
const BOX_CACHE_LIMIT: usize = 256;
#[derive(Default)]
struct BoxCache {
    geometry: std::collections::HashMap<[u32; 7], BoxGeometry, horizon_world_189::Keys>,
}

impl BoxCache {
    fn get(&mut self, cube: Cuboid) -> Option<&BoxGeometry> {
        let key = [
            cube.u.to_bits(),
            cube.v.to_bits(),
            cube.origin[0].to_bits(),
            cube.origin[1].to_bits(),
            cube.origin[2].to_bits(),
            cube.inflate.to_bits(),
            u32::from(cube.size[0])
                | (u32::from(cube.size[1]) << 8)
                | (u32::from(cube.size[2]) << 16)
                | (u32::from(cube.mirror) << 24),
        ];
        if self.geometry.len() < BOX_CACHE_LIMIT {
            Some(
                self.geometry
                    .entry(key)
                    .or_insert_with(|| BoxGeometry::new(cube)),
            )
        } else {
            self.geometry.get(&key)
        }
    }
}

thread_local! {
    static BOX_CACHE: std::cell::RefCell<BoxCache> = std::cell::RefCell::new(BoxCache::default());
}

/// An emote's bend of a limb at its elbow or knee (bendy limbs): the half
/// past the joint turns `angle` radians about a level axis `axis` radians
/// round from +X through `pivot` (part pixels), and the crease ring turns
/// half as far, widened so both halves meet without a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub angle: f32,
    pub axis: f32,
    pub pivot: Vec3,
}

impl Bend {
    pub fn apply(&self, p: Vec3) -> Vec3 {
        const EDGE: f32 = 1e-3;
        let d = p - self.pivot;
        if d.y < -EDGE {
            return p;
        }
        let axis = Vec3::new(self.axis.cos(), 0.0, self.axis.sin());
        if d.y > EDGE {
            return self.pivot + Quat::from_axis_angle(axis, self.angle) * d;
        }
        let half = self.angle * 0.5;
        let along = axis * d.dot(axis);
        let across = (d - along) / half.cos().abs().max(0.5);
        self.pivot + Quat::from_axis_angle(axis, half) * (along + across)
    }
}

/// One face of a box in world space, wound outward as `BoxGeometry::emit`.
fn emit_face(
    out: &mut Vec<Vertex>,
    points: [Vec3; 4],
    uv: [[f32; 2]; 4],
    outward: bool,
    layer: u32,
    tint: [f32; 3],
) {
    let normal = (points[1] - points[0]).cross(points[2] - points[0]);
    if normal.length_squared() == 0.0 {
        return;
    }
    let normal = normal.normalize();
    let order = if outward {
        [0, 1, 2, 0, 2, 3]
    } else {
        [0, 2, 1, 0, 3, 2]
    };
    let facing = if outward { normal } else { -normal };
    let color = tint.map(|channel| channel * shade(facing));
    out.extend(order.map(|index| Vertex {
        position: points[index].to_array(),
        uv: uv[index],
        layer,
        color,
        hurt: 0.0,
    }));
}

/// A limb box bent at `bend`: its side faces split at the joint so the two
/// halves and the crease deform separately.
fn add_bent(
    out: &mut Vec<Vertex>,
    matrix: Mat4,
    cube: Cuboid,
    layer: impl Into<u32>,
    tint: [f32; 3],
    bend: &Bend,
) {
    let layer = layer.into();
    let geometry = BoxGeometry::new(cube);
    let joint = bend.pivot.y;
    let flat_centre = matrix.transform_point3(geometry.centre);
    let place = |p: Vec3| matrix.transform_point3(bend.apply(p));
    for face in &geometry.faces {
        let local = face.corners.map(|index| geometry.corners[index]);
        // Which way is out, judged on the unbent box.
        let flat = local.map(|p| matrix.transform_point3(p));
        let normal = (flat[1] - flat[0]).cross(flat[2] - flat[0]);
        if normal.length_squared() == 0.0 {
            continue;
        }
        let outward = normal.dot((flat[0] + flat[2]) * 0.5 - flat_centre) >= 0.0;
        let (low, high) = local
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        if !(low < joint && high > joint) {
            emit_face(out, local.map(place), face.uv, outward, layer, tint);
            continue;
        }
        // A side: cut each vertical edge at the joint.
        let cut = |a: usize, b: usize| {
            let (p, q) = (local[a], local[b]);
            let t = (joint - p.y) / (q.y - p.y);
            let uv = [
                face.uv[a][0] + (face.uv[b][0] - face.uv[a][0]) * t,
                face.uv[a][1] + (face.uv[b][1] - face.uv[a][1]) * t,
            ];
            (p + (q - p) * t, uv)
        };
        // Corners 0-3 and 1-2 are the vertical edges of a side face when
        // 0 and 1 share a height, else 0-1 and 3-2.
        let (edges, pairs) = if (local[0].y - local[1].y).abs() < 1e-4 {
            ([(0, 3), (1, 2)], true)
        } else {
            ([(0, 1), (3, 2)], false)
        };
        let (m0, uv0) = cut(edges[0].0, edges[0].1);
        let (m1, uv1) = cut(edges[1].0, edges[1].1);
        let (first, second) = if pairs {
            (
                (
                    [local[0], local[1], m1, m0],
                    [face.uv[0], face.uv[1], uv1, uv0],
                ),
                (
                    [m0, m1, local[2], local[3]],
                    [uv0, uv1, face.uv[2], face.uv[3]],
                ),
            )
        } else {
            (
                (
                    [local[0], m0, m1, local[3]],
                    [face.uv[0], uv0, uv1, face.uv[3]],
                ),
                (
                    [m0, local[1], local[2], m1],
                    [uv0, face.uv[1], face.uv[2], uv1],
                ),
            )
        };
        for (points, uv) in [first, second] {
            emit_face(out, points.map(place), uv, outward, layer, tint);
        }
    }
}

/// A limb box, bent when an emote bends it.
fn add_limb(
    out: &mut Vec<Vertex>,
    matrix: Mat4,
    cube: Cuboid,
    layer: impl Into<u32>,
    tint: [f32; 3],
    bend: Option<&Bend>,
) {
    match bend {
        Some(bend) => add_bent(out, matrix, cube, layer, tint, bend),
        None => add(out, matrix, cube, layer, tint),
    }
}

/// Append one `ModelBox` under the current frame's transform and material.
fn add(out: &mut Vec<Vertex>, matrix: Mat4, cube: Cuboid, layer: impl Into<u32>, tint: [f32; 3]) {
    let layer = layer.into();
    BOX_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(geometry) = cache.get(cube) {
            geometry.emit(out, matrix, layer, tint);
        } else {
            BoxGeometry::new(cube).emit(out, matrix, layer, tint);
        }
    });
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Interpolated yaw across the ±180 seam, as `RendererLivingEntity`.
fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut delta = b - a;
    while delta < -180.0 {
        delta += 360.0;
    }
    while delta >= 180.0 {
        delta -= 360.0;
    }
    a + delta * t
}

fn position(entity: &Entity, partial: f32, origin: [i64; 3]) -> Vec3 {
    let p = f64::from(partial);
    Vec3::new(
        (entity.previous[0] + (entity.position[0] - entity.previous[0]) * p - origin[0] as f64)
            as f32,
        (entity.previous[1] + (entity.position[1] - entity.previous[1]) * p - origin[1] as f64)
            as f32,
        (entity.previous[2] + (entity.position[2] - entity.previous[2]) * p - origin[2] as f64)
            as f32,
    )
}

/// `ModelPlayer` with `ModelBiped.setRotationAngles`, drawn by `RenderPlayer`.
fn player(
    out: &mut Vec<Vertex>,
    entity: &Entity,
    slim: bool,
    partial: f32,
    origin: [i64; 3],
    registry: Option<&crate::terrain::Registry>,
    binding: Option<&crate::skins::Binding>,
    cast: bool,
    glint: &mut Vec<Vertex>,
    millis: u64,
) {
    let glint_layer = registry.and_then(|r| r.sprite("enchanted_item_glint"));
    let mut at = position(entity, partial, origin);
    let sneaking = entity.sneaking();
    if sneaking {
        at.y -= 0.125;
    }
    let body_yaw = lerp_angle(entity.previous_body_yaw, entity.body_yaw, partial);
    let head_yaw = lerp_angle(entity.previous_head_yaw, entity.head_yaw, partial) - body_yaw;
    let amount = lerp(entity.previous_limb_amount, entity.limb_amount, partial).min(1.0);
    let swing = entity.limb_swing - entity.limb_amount * (1.0 - partial);
    let age = entity.age as f32 + partial;
    let base = Mat4::from_translation(at)
        * Mat4::from_rotation_y((180.0 - body_yaw).to_radians())
        * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0))
        * Mat4::from_scale(Vec3::splat(0.9375))
        * Mat4::from_translation(Vec3::new(0.0, -1.5078125, 0.0));
    let degrees = 180.0 / PI;
    let mut head = [
        lerp(entity.previous_pitch, entity.pitch, partial) / degrees,
        head_yaw / degrees,
        0.0,
    ];
    let mut body = [0.0f32; 3];
    let mut right_arm = [(swing * 0.6662 + PI).cos() * 2.0 * amount * 0.5, 0.0, 0.0];
    let mut left_arm = [(swing * 0.6662).cos() * 2.0 * amount * 0.5, 0.0, 0.0];
    let mut right_leg = [(swing * 0.6662).cos() * 1.4 * amount, 0.0, 0.0];
    let mut left_leg = [(swing * 0.6662 + PI).cos() * 1.4 * amount, 0.0, 0.0];
    if entity.equipment[0].is_some() {
        if entity.flags & 0x10 != 0
            && entity.equipment[0]
                .as_ref()
                .is_some_and(|i| matches!(i.id, 267 | 268 | 272 | 276 | 283))
        {
            right_arm[0] = right_arm[0] * 0.5 - PI * 0.3;
            right_arm[1] = -PI / 6.0;
        } else {
            right_arm[0] = right_arm[0] * 0.5 - PI / 10.0;
        }
    }
    let arm_width = if slim { 3.0 } else { 4.0 };
    let mut right_arm_point = [-5.0, if slim { 2.5 } else { 2.0 }, 0.0];
    let mut left_arm_point = [5.0, if slim { 2.5 } else { 2.0 }, 0.0];
    if let Some(ticks) = entity.swing {
        let progress = (f32::from(ticks) + partial) / 6.0;
        body[1] = (progress.sqrt() * PI * 2.0).sin() * 0.2;
        right_arm_point[2] = body[1].sin() * 5.0;
        right_arm_point[0] = -body[1].cos() * 5.0;
        left_arm_point[2] = -body[1].sin() * 5.0;
        left_arm_point[0] = body[1].cos() * 5.0;
        right_arm[1] += body[1];
        left_arm[1] += body[1];
        left_arm[0] += body[1];
        let eased = 1.0 - (1.0 - progress).powi(4);
        let lift = (eased * PI).sin();
        let reach = (progress * PI).sin() * -(head[0] - 0.7) * 0.75;
        right_arm[0] -= lift * 1.2 + reach;
        right_arm[1] += body[1] * 2.0;
        right_arm[2] += (progress * PI).sin() * -0.4;
    }
    let (leg_y, leg_z, head_y) = if sneaking {
        body[0] = 0.5;
        right_arm[0] += 0.4;
        left_arm[0] += 0.4;
        (9.0, 4.0, 1.0)
    } else {
        (12.0, 0.1, 0.0)
    };
    right_arm[2] += (age * 0.09).cos() * 0.05 + 0.05;
    left_arm[2] -= (age * 0.09).cos() * 0.05 + 0.05;
    right_arm[0] += (age * 0.067).sin() * 0.05;
    left_arm[0] -= (age * 0.067).sin() * 0.05;
    // `aimedBow`: both arms follow the head while a bow is drawn.
    if entity.flags & 0x10 != 0 && entity.equipment[0].as_ref().is_some_and(|i| i.id == 261) {
        let pitch = head[0].clamp(-PI / 2.0, PI / 2.0);
        right_arm = [-PI / 2.0 + pitch, -0.1 + head[1], 0.0];
        left_arm = [-PI / 2.0 + pitch, 0.1 + head[1] + 0.4, 0.0];
        right_arm[2] += (age * 0.09).cos() * 0.05 + 0.05;
        left_arm[2] -= (age * 0.09).cos() * 0.05 + 0.05;
        right_arm[0] += (age * 0.067).sin() * 0.05;
        left_arm[0] -= (age * 0.067).sin() * 0.05;
    }
    head[0] = head[0].clamp(-PI / 2.0, PI / 2.0);
    // Bob emotes: the local player's limbs follow the dance, blended in and
    // out, and the whole body may move and turn about its middle.
    let emote = crate::cosmetics::emote_for(entity.uuid);
    let mut base = base;
    if let Some(emote) = &emote {
        let w = emote.weight;
        let blend = |angles: &mut [f32; 3], name: &str| {
            if let Some(target) = emote.bone(name) {
                for i in 0..3 {
                    angles[i] += (target[i] - angles[i]) * w;
                }
            }
        };
        blend(&mut head, "head");
        blend(&mut body, "body");
        blend(&mut right_arm, "right_arm");
        blend(&mut left_arm, "left_arm");
        blend(&mut right_leg, "right_leg");
        blend(&mut left_leg, "left_leg");
        if let Some((offset, turn)) = emote.root() {
            let middle = Vec3::new(0.0, 12.0 / 16.0, 0.0);
            base = base
                * Mat4::from_translation(Vec3::from(offset) * (w / 16.0) + middle)
                * Mat4::from_rotation_z(turn[2] * w)
                * Mat4::from_rotation_y(turn[1] * w)
                * Mat4::from_rotation_x(turn[0] * w)
                * Mat4::from_translation(-middle);
        }
    }
    let emoting = emote.as_ref().is_some_and(|e| e.weight > 0.5);
    // Bendy limbs: the emote's elbow and knee bends, faded with it.
    let arm_width_px = if slim { 3.0 } else { 4.0 };
    let bend = |track: &str, pivot: [f32; 3]| {
        let emote = emote.as_ref()?;
        let (angle, axis) = emote.bend(track)?;
        let angle = angle * emote.weight;
        (angle.abs() > 1e-3).then(|| Bend {
            angle,
            axis,
            pivot: Vec3::from(pivot),
        })
    };
    let right_x_px = if slim { -2.0 } else { -3.0 };
    let right_elbow = bend(
        "right_arm_bend",
        [right_x_px + arm_width_px / 2.0, 4.0, 0.0],
    );
    let left_elbow = bend("left_arm_bend", [-1.0 + arm_width_px / 2.0, 4.0, 0.0]);
    let right_knee = bend("right_leg_bend", [0.0, 6.0, 0.0]);
    let left_knee = bend("left_leg_bend", [0.0, 6.0, 0.0]);
    // The spine: an emote may curl the chest over the hips about the waist
    // (`body_bend`). Head and arms ride on the chest; the lower half of the
    // torso is bent back by the same angle so it stays with the hips.
    let waist = Vec3::new(0.0, 7.0, 0.0);
    let spine = bend("body_bend", waist.to_array());
    let chest = spine.as_ref().map_or(base, |b| {
        let axis = Vec3::new(b.axis.cos(), 0.0, b.axis.sin());
        base * Mat4::from_translation(waist / 16.0)
            * Mat4::from_quat(Quat::from_axis_angle(axis, b.angle))
            * Mat4::from_translation(-waist / 16.0)
    });
    let hips_bend = spine.map(|b| Bend {
        angle: -b.angle,
        ..b
    });
    let skin = binding.map_or_else(
        || {
            if slim {
                Texture::Alex as u32
            } else {
                Texture::Steve as u32
            }
        },
        |b| b.skin,
    );
    let white = [1.0; 3];
    // 3D Skins: the second layer as voxels on players near the camera.
    let mods = world_mods();
    let near = mods.skin_3d && {
        let d2: f64 = (0..3)
            .map(|a| (entity.position[a] - mods.eye[a]).powi(2))
            .sum();
        d2 < crate::skin3d::RANGE * crate::skin3d::RANGE
    };
    let voxels = near.then(|| crate::skin3d::get(entity.uuid)).flatten();
    let layer2 = |out: &mut Vec<Vertex>, matrix: Mat4, cube: Cuboid, piece: crate::skin3d::Part| {
        match &voxels {
            Some(v) => crate::skin3d::emit(out, matrix, v.part(piece), skin, white),
            None => add(out, matrix, cube, skin, white),
        }
    };
    let layer2_limb = |out: &mut Vec<Vertex>,
                       matrix: Mat4,
                       cube: Cuboid,
                       piece: crate::skin3d::Part,
                       bend: Option<&Bend>| {
        match (&voxels, bend) {
            (Some(v), Some(b)) => {
                crate::skin3d::emit_deformed(out, matrix, v.part(piece), skin, white, &|p| {
                    b.apply(p)
                })
            }
            (_, None) => layer2(out, matrix, cube, piece),
            (None, Some(b)) => add_bent(out, matrix, cube, skin, white, b),
        }
    };
    let head_matrix = part(chest, [0.0, head_y, 0.0], head);
    add(
        out,
        head_matrix,
        cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
        skin,
        white,
    );
    // Living Faces: eyelids of the player's own skin (the row above each
    // eye) laid over the eyes, a hair in front of the face.
    if world_mods().faces && eyes_shut(entity.uuid, millis, entity.hurt_time > 0) {
        // A box one pixel deep whose front face (texture at u+1, v+1) is the
        // skin just above each eye: columns 9-10 and 13-14, row 11.
        for (x, u) in [(-3.0, 8.0), (1.0, 12.0)] {
            let lid = Cuboid {
                u,
                v: 10.0,
                origin: [x, -4.0, -4.04],
                size: [2, 1, 1],
                inflate: 0.0,
                mirror: false,
            };
            add(out, head_matrix, lid, skin, white);
        }
    }
    if entity.skin_parts & 64 != 0 {
        layer2(
            out,
            head_matrix,
            cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.5),
            crate::skin3d::Part::Hat,
        );
    }
    let body_matrix = part(chest, [0.0; 3], body);
    add_limb(
        out,
        body_matrix,
        cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4]),
        skin,
        white,
        hips_bend.as_ref(),
    );
    if entity.skin_parts & 2 != 0 {
        layer2_limb(
            out,
            body_matrix,
            cuboid(16.0, 32.0, [-4.0, 0.0, -2.0], [8, 12, 4]).inflated(0.25),
            crate::skin3d::Part::Jacket,
            hips_bend.as_ref(),
        );
    }
    let arm = [arm_width as u8, 12, 4];
    let right = part(chest, right_arm_point, right_arm);
    let left = part(chest, left_arm_point, left_arm);
    let right_x = if slim { -2.0 } else { -3.0 };
    add_limb(
        out,
        right,
        cuboid(40.0, 16.0, [right_x, -2.0, -2.0], arm),
        skin,
        white,
        right_elbow.as_ref(),
    );
    if entity.skin_parts & 8 != 0 {
        layer2_limb(
            out,
            right,
            cuboid(40.0, 32.0, [right_x, -2.0, -2.0], arm).inflated(0.25),
            crate::skin3d::Part::RightSleeve,
            right_elbow.as_ref(),
        );
    }
    add_limb(
        out,
        left,
        cuboid(32.0, 48.0, [-1.0, -2.0, -2.0], arm),
        skin,
        white,
        left_elbow.as_ref(),
    );
    if entity.skin_parts & 4 != 0 {
        layer2_limb(
            out,
            left,
            cuboid(48.0, 48.0, [-1.0, -2.0, -2.0], arm).inflated(0.25),
            crate::skin3d::Part::LeftSleeve,
            left_elbow.as_ref(),
        );
    }
    let right = part(base, [-1.9, leg_y, leg_z], right_leg);
    let left = part(base, [1.9, leg_y, leg_z], left_leg);
    add_limb(
        out,
        right,
        cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, 12, 4]),
        skin,
        white,
        right_knee.as_ref(),
    );
    if entity.skin_parts & 32 != 0 {
        layer2_limb(
            out,
            right,
            cuboid(0.0, 32.0, [-2.0, 0.0, -2.0], [4, 12, 4]).inflated(0.25),
            crate::skin3d::Part::RightTrousers,
            right_knee.as_ref(),
        );
    }
    add_limb(
        out,
        left,
        cuboid(16.0, 48.0, [-2.0, 0.0, -2.0], [4, 12, 4]),
        skin,
        white,
        left_knee.as_ref(),
    );
    if entity.skin_parts & 16 != 0 {
        layer2_limb(
            out,
            left,
            cuboid(0.0, 48.0, [-2.0, 0.0, -2.0], [4, 12, 4]).inflated(0.25),
            crate::skin3d::Part::LeftTrousers,
            left_knee.as_ref(),
        );
    }
    for (slot, item) in entity.equipment.iter().enumerate().skip(1) {
        let Some(item) = item else { continue };
        let Some(texture) = armor_texture(item.id, slot) else {
            continue;
        };
        let inflation = if slot == 2 { 0.5 } else { 1.0 };
        let tint = leather_colour(item);
        let piece = out.len();
        let mut draw =
            |matrix, cube: Cuboid| add(out, matrix, cube.inflated(inflation), texture, tint);
        match slot {
            4 => draw(head_matrix, cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8])),
            3 => {
                draw(
                    body_matrix,
                    cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4]),
                );
                draw(
                    part(base, right_arm_point, right_arm),
                    cuboid(40.0, 16.0, [-3.0, -2.0, -2.0], [4, 12, 4]),
                );
                let mut cube = cuboid(40.0, 16.0, [-1.0, -2.0, -2.0], [4, 12, 4]);
                cube.mirror = true;
                draw(part(base, left_arm_point, left_arm), cube);
            }
            2 => {
                draw(
                    body_matrix,
                    cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4]),
                );
                draw(right, cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, 12, 4]));
                draw(left, cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, 12, 4]));
            }
            1 => {
                draw(right, cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, 12, 4]));
                draw(left, cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, 12, 4]));
            }
            _ => {}
        }
        if let Some(layer) = glint_layer.filter(|_| has_glint(item)) {
            armor_glint(glint, &out[piece..], layer, age);
        }
    }
    if let Some(item) = entity.equipment[0].as_ref().filter(|_| !emoting) {
        // `LayerHeldItem`: the arm's item point, back in block units.
        let hand = part(base, right_arm_point, right_arm)
            * Mat4::from_translation(Vec3::new(-1.0, 7.0, 1.0))
            * Mat4::from_scale(Vec3::splat(16.0));
        if let Some(registry) = registry {
            let used = (entity.flags & 0x10 != 0).then_some(entity.use_ticks as f32);
            let held = out.len();
            crate::hand::third_person(out, hand, item, registry, sneaking, used, cast);
            if let Some(layer) = glint_layer.filter(|_| item.id != 397 && has_glint(item)) {
                item_glint(glint, &out[held..], layer, millis);
            }
        } else if let Some(layer) = held_texture(item.id).map(|t| t as u32) {
            sprite(
                out,
                hand * Mat4::from_scale(Vec3::splat(1.0 / 16.0))
                    * Mat4::from_rotation_x(-PI / 2.0)
                    * Mat4::from_rotation_y(PI),
                layer,
            );
        }
    }
    // Bob cosmetics on the local player, and the props of its emote.
    let bones = crate::cosmetics::Bones {
        root: base * Mat4::from_scale(Vec3::splat(1.0 / 16.0)),
        head: head_matrix,
        body: body_matrix,
        right_arm: part(chest, right_arm_point, right_arm),
        left_arm: part(chest, left_arm_point, left_arm),
        right_leg: part(base, [-1.9, leg_y, leg_z], right_leg),
        left_leg: part(base, [1.9, leg_y, leg_z], left_leg),
    };
    let motion = crate::cosmetics::Motion {
        seconds: millis as f32 / 1000.0,
        walk: amount,
        sneaking,
        speed: (entity.position[0] - entity.previous[0])
            .hypot(entity.position[2] - entity.previous[2]) as f32,
        rise: (entity.position[1] - entity.previous[1]) as f32,
        turn: {
            let d = entity.body_yaw - entity.previous_body_yaw;
            (d + 180.0).rem_euclid(360.0) - 180.0
        },
    };
    let layer = |name: &str| registry.and_then(|r| r.cosmetic_layer(name));
    for piece in crate::cosmetics::worn(entity.uuid, &bones, &motion, &layer, emote.as_ref()) {
        let c = piece.cube;
        let start = out.len();
        add(
            out,
            piece.matrix,
            Cuboid {
                u: c.uv[0],
                v: c.uv[1],
                origin: c.origin,
                size: c.size,
                inflate: c.inflate,
                mirror: c.mirror,
            },
            piece.layer,
            [1.0; 3],
        );
        if piece.glow {
            for vertex in &mut out[start..] {
                vertex.color = [1.0; 3];
            }
        }
    }
    if entity.skin_parts & 1 != 0
        && !crate::cosmetics::wears_cape(entity.uuid)
        && let Some(cape) = binding.and_then(|b| b.cape)
    {
        let sway = (swing * 6.0).sin() * amount * 32.0;
        let angle = (6.0 + sway + if sneaking { 25.0 } else { 0.0 }).to_radians();
        let matrix = part(
            base,
            [0.0, if sneaking { 2.0 } else { 0.0 }, 2.0],
            [-angle, 0.0, 0.0],
        );
        add(
            out,
            matrix,
            cuboid(0.0, 0.0, [-5.0, 0.0, 0.0], [10, 16, 1]),
            cape,
            [1.0; 3],
        );
    }
}

fn armor_texture(id: i16, slot: usize) -> Option<Texture> {
    let offset = id.checked_sub(298)?;
    if !(0..20).contains(&offset) || 4 - offset as usize % 4 != slot {
        return None;
    }
    let leggings = slot == 2;
    Some(match (offset / 4, leggings) {
        (0, false) => Texture::Leather1,
        (0, true) => Texture::Leather2,
        (1, false) => Texture::Chain1,
        (1, true) => Texture::Chain2,
        (2, false) => Texture::Iron1,
        (2, true) => Texture::Iron2,
        (3, false) => Texture::Diamond1,
        (3, true) => Texture::Diamond2,
        (4, false) => Texture::Gold1,
        (4, true) => Texture::Gold2,
        _ => return None,
    })
}

fn leather_colour(item: &horizon_protocol_47::nbt::Item) -> [f32; 3] {
    if !(298..=301).contains(&item.id) {
        return [1.0; 3];
    }
    let colour = item
        .nbt
        .as_ref()
        .and_then(|n| n.get("display"))
        .and_then(|n| n.get("color"))
        .and_then(|n| n.as_int())
        .unwrap_or(0xa06540);
    [
        ((colour >> 16) & 255) as f32 / 255.0,
        ((colour >> 8) & 255) as f32 / 255.0,
        (colour & 255) as f32 / 255.0,
    ]
}

fn held_texture(id: i16) -> Option<Texture> {
    Some(match id {
        268 => Texture::WoodSword,
        272 => Texture::StoneSword,
        267 => Texture::IronSword,
        276 => Texture::DiamondSword,
        283 => Texture::GoldSword,
        261 => Texture::Bow,
        _ => return None,
    })
}

/// Double-sided item sprite attached to the animated hand. Alpha cutout
/// retains the owned item's silhouette.
fn sprite(out: &mut Vec<Vertex>, matrix: Mat4, texture: u32) {
    let points = [
        [-8.0, 0.0, 0.0],
        [-8.0, -16.0, 0.0],
        [8.0, -16.0, 0.0],
        [8.0, 0.0, 0.0],
    ];
    let uv = [[0.0, 16.0], [0.0, 0.0], [16.0, 0.0], [16.0, 16.0]];
    for i in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
        out.push(Vertex {
            position: matrix.transform_point3(Vec3::from(points[i])).to_array(),
            uv: uv[i].map(|v| v / LAYER_SIZE as f32),
            layer: texture,
            color: [1.0; 3],
            hurt: 0.0,
        });
    }
}

/// Standard zombie and skeleton boxes with `ModelZombie` arm animation.
fn humanoid_mob(
    out: &mut Vec<Vertex>,
    entity: &Entity,
    partial: f32,
    origin: [i64; 3],
    registry: Option<&crate::terrain::Registry>,
) {
    let skeleton = entity.kind == Kind::Mob(51);
    let texture = if skeleton && entity.variant == 1 {
        Texture::WitherSkeleton
    } else if skeleton {
        Texture::Skeleton
    } else if entity.kind == Kind::Mob(57) {
        Texture::Pigman
    } else {
        Texture::Zombie
    };
    let yaw = lerp_angle(entity.previous_body_yaw, entity.body_yaw, partial);
    let head_yaw = lerp_angle(entity.previous_head_yaw, entity.head_yaw, partial) - yaw;
    let base = Mat4::from_translation(position(entity, partial, origin))
        * Mat4::from_rotation_y((180.0 - yaw).to_radians())
        * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0))
        * Mat4::from_scale(Vec3::splat(if skeleton && entity.variant == 1 {
            1.2
        } else {
            1.0
        }))
        * Mat4::from_translation(Vec3::new(0.0, -1.507_812_5, 0.0));
    let head_base = if entity.child {
        base * Mat4::from_scale(Vec3::splat(0.75)) * Mat4::from_translation(Vec3::Y)
    } else {
        base
    };
    let held_base = if entity.child {
        base * Mat4::from_translation(Vec3::Y * 0.625)
            * Mat4::from_rotation_x(20_f32.to_radians())
            * Mat4::from_scale(Vec3::splat(0.5))
    } else {
        base
    };
    let base = if entity.child {
        base * Mat4::from_scale(Vec3::splat(0.5)) * Mat4::from_translation(Vec3::Y * 1.5)
    } else {
        base
    };
    let amount = lerp(entity.previous_limb_amount, entity.limb_amount, partial).min(1.0);
    let limb = entity.limb_swing - entity.limb_amount * (1.0 - partial);
    let age = entity.age as f32 + partial;
    let progress = entity
        .swing
        .map_or(0.0, |tick| (f32::from(tick) + partial) / 6.0);
    let strike = (progress * PI).sin();
    let recovery = ((1.0 - (1.0 - progress).powi(2)) * PI).sin();
    let arm_x = -PI / 2.0 - strike * 1.2 + recovery * 0.4;
    let idle_z = (age * 0.09).cos() * 0.05 + 0.05;
    let idle_x = (age * 0.067).sin() * 0.05;
    let white = [1.0; 3];
    let head = part(
        head_base,
        [0.0; 3],
        [
            lerp(entity.previous_pitch, entity.pitch, partial).to_radians(),
            head_yaw.to_radians(),
            0.0,
        ],
    );
    add(
        out,
        head,
        cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
        texture,
        white,
    );
    if !skeleton {
        add(
            out,
            head,
            cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.5),
            texture,
            white,
        );
    }
    add(
        out,
        part(base, [0.0; 3], [0.0; 3]),
        cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4]),
        texture,
        white,
    );
    let (width, depth, right_x, z) = if skeleton {
        (2, 2, -1.0, -1.0)
    } else {
        (4, 4, -3.0, -2.0)
    };
    for (side, mirror) in [(-1.0, false), (1.0, true)] {
        let arm = part(
            base,
            [side * 5.0, 2.0, 0.0],
            [
                arm_x - side * idle_x,
                side * (0.1 - strike * 0.6),
                -side * idle_z,
            ],
        );
        let mut arm_box = cuboid(
            40.0,
            16.0,
            [if mirror { -1.0 } else { right_x }, -2.0, z],
            [width, 12, depth],
        );
        arm_box.mirror = mirror;
        add(out, arm, arm_box, texture, white);
        if !mirror && let (Some(item), Some(registry)) = (&entity.equipment[0], registry) {
            let hand = part(
                held_base,
                [side * 5.0, 2.0, 0.0],
                [
                    arm_x - side * idle_x,
                    side * (0.1 - strike * 0.6),
                    -side * idle_z,
                ],
            ) * Mat4::from_translation(Vec3::new(-1.0, 7.0, 1.0))
                * Mat4::from_scale(Vec3::splat(16.0));
            crate::hand::third_person(out, hand, item, registry, false, None, false);
        }
        let leg = part(
            base,
            [side * 1.9, 12.0, 0.0],
            [
                (limb * 0.6662 + if mirror { PI } else { 0.0 }).cos() * 1.4 * amount,
                0.0,
                0.0,
            ],
        );
        let mut leg_box = cuboid(
            0.0,
            16.0,
            [if skeleton { -1.0 } else { -2.0 }, 0.0, z],
            [width, 12, depth],
        );
        leg_box.mirror = mirror;
        add(out, leg, leg_box, texture, white);
    }
}

/// Owned adult creeper, pig, cow and villager model boxes.
fn common_mob(out: &mut Vec<Vertex>, entity: &Entity, partial: f32, origin: [i64; 3]) {
    let yaw = lerp_angle(entity.previous_body_yaw, entity.body_yaw, partial);
    let head_yaw = lerp_angle(entity.previous_head_yaw, entity.head_yaw, partial) - yaw;
    let base = Mat4::from_translation(position(entity, partial, origin))
        * Mat4::from_rotation_y((180.0 - yaw).to_radians())
        * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0))
        * Mat4::from_translation(Vec3::new(0.0, -1.5078125, 0.0));
    let amount = lerp(entity.previous_limb_amount, entity.limb_amount, partial).min(1.0);
    let limb = entity.limb_swing - entity.limb_amount * (1.0 - partial);
    let texture = match entity.kind {
        Kind::Mob(50) => Texture::CreeperMob,
        Kind::Mob(90) => Texture::Pig,
        Kind::Mob(92) => Texture::Cow,
        _ => Texture::Villager,
    };
    let mut draw = |matrix, cube| add(out, matrix, cube, texture, [1.0; 3]);
    if entity.kind == Kind::Mob(120) {
        let head = part(
            base,
            [0.0; 3],
            [
                lerp(entity.previous_pitch, entity.pitch, partial).to_radians(),
                head_yaw.to_radians(),
                0.0,
            ],
        );
        draw(head, cuboid(0.0, 0.0, [-4.0, -10.0, -4.0], [8, 10, 8]));
        draw(head, cuboid(24.0, 0.0, [-1.0, -3.0, -6.0], [2, 4, 2]));
        let body = part(base, [0.0; 3], [0.0; 3]);
        draw(body, cuboid(16.0, 20.0, [-4.0, 0.0, -3.0], [8, 12, 6]));
        draw(
            body,
            cuboid(0.0, 38.0, [-4.0, 0.0, -3.0], [8, 18, 6]).inflated(0.5),
        );
        let arms = part(base, [0.0, 3.0, -1.0], [-0.75, 0.0, 0.0]);
        for x in [-8.0, 4.0] {
            draw(arms, cuboid(44.0, 22.0, [x, -2.0, -2.0], [4, 8, 4]));
        }
        draw(arms, cuboid(40.0, 38.0, [-4.0, 2.0, -2.0], [8, 4, 4]));
        for (x, phase) in [(-2.0, 0.0), (2.0, PI)] {
            draw(
                part(
                    base,
                    [x, 12.0, 0.0],
                    [(limb * 0.6662 + phase).cos() * 0.7 * amount, 0.0, 0.0],
                ),
                cuboid(0.0, 22.0, [-2.0, 0.0, -2.0], [4, 12, 4]),
            );
        }
        return;
    }
    let creeper = entity.kind == Kind::Mob(50);
    let cow = entity.kind == Kind::Mob(92);
    let head_at = if creeper {
        [0.0, 6.0, 0.0]
    } else if cow {
        [0.0, 4.0, -8.0]
    } else {
        [0.0, 12.0, -6.0]
    };
    let head_base = if entity.child {
        base * Mat4::from_translation(Vec3::new(
            0.0,
            if cow { 0.5 } else { 0.25 },
            if cow { 0.375 } else { 0.25 },
        ))
    } else {
        base
    };
    let head = part(
        head_base,
        head_at,
        [
            lerp(entity.previous_pitch, entity.pitch, partial).to_radians(),
            head_yaw.to_radians(),
            0.0,
        ],
    );
    let head_box = if creeper {
        cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8])
    } else if cow {
        cuboid(0.0, 0.0, [-4.0, -4.0, -6.0], [8, 8, 6])
    } else {
        cuboid(0.0, 0.0, [-4.0, -4.0, -8.0], [8, 8, 8])
    };
    draw(head, head_box);
    if cow {
        for x in [-5.0, 4.0] {
            draw(head, cuboid(22.0, 0.0, [x, -5.0, -4.0], [1, 3, 1]));
        }
    } else if !creeper {
        draw(head, cuboid(16.0, 16.0, [-2.0, 0.0, -9.0], [4, 3, 1]));
    }
    let base = if entity.child {
        base * Mat4::from_scale(Vec3::splat(0.5)) * Mat4::from_translation(Vec3::Y * 1.5)
    } else {
        base
    };
    let body = if creeper {
        part(base, [0.0, 6.0, 0.0], [0.0; 3])
    } else {
        part(
            base,
            [0.0, if cow { 5.0 } else { 11.0 }, 2.0],
            [PI / 2.0, 0.0, 0.0],
        )
    };
    draw(
        body,
        if creeper {
            cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4])
        } else if cow {
            cuboid(18.0, 4.0, [-6.0, -10.0, -7.0], [12, 18, 10])
        } else {
            cuboid(28.0, 8.0, [-5.0, -10.0, -7.0], [10, 16, 8])
        },
    );
    if cow {
        draw(body, cuboid(52.0, 0.0, [-2.0, 2.0, -8.0], [4, 6, 1]));
    }
    let leg_h = if cow { 12 } else { 6 };
    let spread = if creeper {
        2.0
    } else if cow {
        4.0
    } else {
        3.0
    };
    for (x, z, phase) in [
        (-spread, if creeper { 4.0 } else { 7.0 }, 0.0),
        (spread, if creeper { 4.0 } else { 7.0 }, PI),
        (
            -spread,
            if creeper {
                -4.0
            } else if cow {
                -6.0
            } else {
                -5.0
            },
            PI,
        ),
        (
            spread,
            if creeper {
                -4.0
            } else if cow {
                -6.0
            } else {
                -5.0
            },
            0.0,
        ),
    ] {
        draw(
            part(
                base,
                [x, 24.0 - f32::from(leg_h), z],
                [(limb * 0.6662 + phase).cos() * 1.4 * amount, 0.0, 0.0],
            ),
            cuboid(0.0, 16.0, [-2.0, 0.0, -2.0], [4, leg_h, 4]),
        );
    }
}

/// Placeholder size (width, height) and tint for non-player entities.
fn placeholder(kind: Kind) -> ([f32; 2], [f32; 3]) {
    let hostile = [0.75, 0.32, 0.30];
    let passive = [0.42, 0.72, 0.38];
    match kind {
        Kind::Mob(50) => ([0.6, 1.7], hostile),
        Kind::Mob(51 | 54 | 57 | 66) => ([0.6, 1.95], hostile),
        Kind::Mob(52) => ([1.4, 0.9], hostile),
        Kind::Mob(53) => ([3.6, 10.8], hostile),
        Kind::Mob(55 | 62) => ([1.0, 1.0], hostile),
        Kind::Mob(56) => ([4.0, 4.0], hostile),
        Kind::Mob(58) => ([0.6, 2.9], hostile),
        Kind::Mob(59) => ([0.7, 0.5], hostile),
        Kind::Mob(60 | 67) => ([0.4, 0.3], hostile),
        Kind::Mob(61) => ([0.6, 1.8], hostile),
        Kind::Mob(63) => ([16.0, 8.0], hostile),
        Kind::Mob(64) => ([0.9, 3.5], hostile),
        Kind::Mob(65) => ([0.5, 0.9], passive),
        Kind::Mob(68) => ([0.85, 0.85], hostile),
        Kind::Mob(90) => ([0.9, 0.9], passive),
        Kind::Mob(91 | 92 | 96) => ([0.9, 1.3], passive),
        Kind::Mob(93) => ([0.4, 0.7], passive),
        Kind::Mob(94) => ([0.95, 0.95], passive),
        Kind::Mob(95) => ([0.6, 0.8], passive),
        Kind::Mob(97) => ([0.7, 1.9], passive),
        Kind::Mob(98 | 101) => ([0.6, 0.7], passive),
        Kind::Mob(99) => ([1.4, 2.9], [0.78, 0.72, 0.62]),
        Kind::Mob(100) => ([1.4, 1.6], passive),
        Kind::Mob(120) => ([0.6, 1.95], [0.78, 0.62, 0.48]),
        Kind::Object(2) => ([0.25, 0.25], [0.95, 0.85, 0.35]),
        Kind::Object(60) => ([0.5, 0.5], [0.85, 0.85, 0.85]),
        Kind::Object(1) => ([1.5, 0.6], [0.55, 0.40, 0.25]),
        Kind::Object(10) => ([0.98, 0.7], [0.5, 0.5, 0.55]),
        Kind::Object(50) => ([0.98, 0.98], [0.85, 0.25, 0.2]),
        Kind::Object(70) => ([0.98, 0.98], [0.7, 0.7, 0.7]),
        Kind::Object(78) => ([0.5, 1.975], [0.8, 0.8, 0.8]),
        Kind::Orb => ([0.5, 0.5], [0.6, 0.95, 0.3]),
        Kind::Mob(_) => ([0.6, 1.8], hostile),
        _ => ([0.25, 0.25], [0.8, 0.8, 0.8]),
    }
}

/// Geometry for every visible tracked entity at the frame's partial tick.
#[allow(clippy::too_many_arguments)]
/// `drawEntityOnScreen`'s transform from entity space to clip space:
/// `translate(x, y, 50)`, `scale(-30, 30, 30)`, `rotate(180, Z)`, then the
/// pitch toward the mouse, inside the interface's orthographic view (y
/// down; depth grows toward the viewer, as reversed-Z wants).
pub fn inventory_model_matrix(at: (f32, f32), look_y: f32, screen: (f32, f32)) -> Mat4 {
    let to_clip = Mat4::from_translation(Vec3::new(-1.0, 1.0, 0.5))
        * Mat4::from_scale(Vec3::new(
            2.0 / screen.0.max(1.0),
            -2.0 / screen.1.max(1.0),
            1.0 / 2000.0,
        ));
    to_clip
        * Mat4::from_translation(Vec3::new(at.0, at.1, 50.0))
        * Mat4::from_scale(Vec3::new(-30.0, 30.0, 30.0))
        * Mat4::from_rotation_z(std::f32::consts::PI)
        * Mat4::from_rotation_x((-(look_y / 40.0).atan() * 20.0).to_radians())
}

/// The cosmetics locker's stage: `drawEntityOnScreen`'s transform with
/// `block` interface pixels to a block and no pitch toward the mouse.
pub fn stage_model_matrix(feet: (f32, f32), block: f32, screen: (f32, f32)) -> Mat4 {
    let to_clip = Mat4::from_translation(Vec3::new(-1.0, 1.0, 0.5))
        * Mat4::from_scale(Vec3::new(
            2.0 / screen.0.max(1.0),
            -2.0 / screen.1.max(1.0),
            1.0 / 2000.0,
        ));
    to_clip
        * Mat4::from_translation(Vec3::new(feet.0, feet.1, 200.0))
        * Mat4::from_scale(Vec3::new(-block, block, block))
        * Mat4::from_rotation_z(std::f32::consts::PI)
}

pub fn entities(
    out: &mut Vec<Vertex>,
    entities: &[(i32, Entity)],
    partial: f32,
    origin: [i64; 3],
    registry: Option<&crate::terrain::Registry>,
    bindings: Option<&crate::skins::Bindings>,
    camera: horizon_protocol_47::play::PositionLook,
    glint: &mut Vec<Vertex>,
    millis: u64,
    angler: Option<&Angler>,
    in_view: &dyn Fn(&Entity) -> bool,
) {
    // Whose bobbers are out: they hold `fishing_rod_cast`.
    let anglers: Vec<i32> = entities
        .iter()
        .filter(|(_, entity)| entity.kind == Kind::Object(90))
        .map(|(_, bobber)| bobber.data)
        .collect();
    for (id, entity) in entities {
        if entity.invisible() && entity.kind != Kind::Object(78) {
            continue;
        }
        let picked;
        let entity = match pickup(entity, entities, partial, angler) {
            Some(at) => {
                let mut moved = entity.clone();
                moved.previous = at;
                moved.position = at;
                picked = moved;
                &picked
            }
            None => entity,
        };
        if !in_view(entity) {
            continue;
        }
        let start = out.len();
        let binding = bindings.and_then(|b| b.get(&entity.uuid));
        match entity.kind {
            Kind::Player { slim } => player(
                out,
                entity,
                binding.map_or(slim, |b| b.slim),
                partial,
                origin,
                registry,
                binding,
                anglers.contains(id),
                glint,
                millis,
            ),
            Kind::Mob(51 | 54 | 57) => humanoid_mob(out, entity, partial, origin, registry),
            Kind::Mob(50 | 90 | 92 | 120) => common_mob(out, entity, partial, origin),
            Kind::Mob(52 | 55 | 58 | 59 | 91 | 93 | 95) => {
                mobs::render(out, entity, partial, origin)
            }
            Kind::Mob(61 | 66 | 94 | 96 | 97 | 98 | 99 | 100 | 101) | Kind::Object(1 | 10 | 78) => {
                missing::render(
                    out, *id, entity, partial, origin, registry, bindings, glint, millis,
                );
            }
            Kind::Painting => crate::framed_art::painting(out, entity, partial, origin),
            Kind::Object(71) => {
                if let Some(registry) = registry {
                    crate::framed_art::frame(out, entity, origin, registry, glint, millis);
                }
            }
            Kind::Object(2) => {
                if let Some(registry) = registry {
                    dropped_item(out, *id, entity, partial, origin, registry);
                }
            }
            Kind::Object(60) => arrow(out, entity, partial, origin),
            Kind::Object(50 | 70) => {
                if let Some(registry) = registry {
                    falling_block(out, entity, partial, origin, registry);
                }
            }
            Kind::Object(61 | 62 | 63 | 64 | 65 | 66 | 72 | 73 | 75 | 76 | 90) | Kind::Orb => {
                if let Some(registry) = registry {
                    billboard_object(out, entity, partial, origin, registry, camera);
                }
            }
            kind => {
                let ([width, height], tint) = placeholder(kind);
                let at = position(entity, partial, origin);
                let yaw = lerp_angle(entity.previous_body_yaw, entity.body_yaw, partial);
                let matrix =
                    Mat4::from_translation(at) * Mat4::from_rotation_y((-yaw).to_radians());
                let w = (width * 16.0).round().clamp(1.0, 255.0) as u8;
                let h = (height * 16.0).round().clamp(1.0, 255.0) as u8;
                let scale = Mat4::from_scale(Vec3::splat(1.0 / 16.0));
                add(
                    out,
                    matrix * scale,
                    cuboid(
                        0.0,
                        0.0,
                        [-f32::from(w) / 2.0, 0.0, -f32::from(w) / 2.0],
                        [w, h, w],
                    ),
                    Texture::White,
                    tint,
                );
            }
        }
        if entity.hurt_time > 0 {
            for vertex in &mut out[start..] {
                vertex.hurt = 0.3;
            }
        }
    }
}

/// The TNT Timer label's height: `renderLivingLabel`'s entity height plus
/// half a block, with primed TNT 0.98 tall. Lower, the text dipped into the
/// block once it swells (up to 1.3 times, about its centre) before exploding.
const TNT_LABEL: f32 = 0.98 + 0.5;

/// TNT Timer's label: seconds left of `fuse` ticks after `age`, green, then
/// yellow under two seconds and red under one.
pub fn tnt_label(fuse: u32, age: u32, partial: f32) -> String {
    let left = ((fuse as f32 - age as f32 - partial) / 20.0).max(0.0);
    let colour = match left {
        l if l < 1.0 => 'c',
        l if l < 2.0 => 'e',
        _ => 'a',
    };
    format!("\u{a7}{colour}{left:.1}s")
}

/// A deterministic float in 0..1 for a seed, standing in for `Random`.
fn noise(seed: u64) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// `java.util.Random`, for render-time sequences vanilla seeds explicitly.
struct JavaRandom(u64);

impl JavaRandom {
    fn new(seed: u64) -> Self {
        Self((seed ^ 0x5_DEEC_E66D) & ((1 << 48) - 1))
    }

    fn next_float(&mut self) -> f32 {
        self.0 = (self.0.wrapping_mul(0x5_DEEC_E66D).wrapping_add(0xB)) & ((1 << 48) - 1);
        (self.0 >> 24) as f32 / (1u32 << 24) as f32
    }
}

pub(crate) fn is_block_item(item: &horizon_protocol_47::nbt::Item) -> bool {
    (1..198).contains(&item.id) && !crate::hand::flat_block(item.id)
}

/// `RenderEntityItem`: bobbing, spinning, extra copies for bigger stacks
/// and each model's `GROUND` transform.
/// Item Physics' tumble: dropped items spin end over end while they fly
/// and, once they land, ease over a quarter second to the nearest resting
/// face (flat items face up or down, blocks square). Items already lying
/// still when first seen never move.
fn tumble(id: i32, entity: &Entity, age: f32, cube: bool) -> f32 {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static LANDED: LazyLock<Mutex<HashMap<i32, Option<(f32, f32)>>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    const RATE: f32 = 0.38;
    const SETTLE: f32 = 5.0;
    let dy = entity.position[1] - entity.previous[1];
    let across =
        (entity.position[0] - entity.previous[0]).hypot(entity.position[2] - entity.previous[2]);
    let flying = dy.abs() > 1e-4 || across > 0.02;
    let rest_step = if cube { PI / 2.0 } else { PI };
    let Ok(mut landed) = LANDED.lock() else {
        return 0.0;
    };
    if landed.len() > 2048 {
        landed.clear();
    }
    let state = landed.entry(id).or_insert(if flying || entity.age < 2 {
        None
    } else {
        Some((0.0, -SETTLE))
    });
    if flying {
        *state = None;
        return (age * RATE) % (2.0 * PI);
    }
    let (from, at) = *state.get_or_insert(((age * RATE) % (2.0 * PI), age));
    let rest = (from / rest_step).round() * rest_step;
    let t = ((age - at) / SETTLE).clamp(0.0, 1.0);
    // Ease out with a small rock past the rest face.
    let ease = 1.0 - (1.0 - t).powi(3);
    let rock = (t * PI).sin() * (1.0 - t) * 0.15 * (rest - from).signum();
    from + (rest - from) * ease + rock
}

fn dropped_item(
    out: &mut Vec<Vertex>,
    id: i32,
    entity: &Entity,
    partial: f32,
    origin: [i64; 3],
    registry: &crate::terrain::Registry,
) {
    let Some(item) = &entity.item else {
        return;
    };
    let age = entity.age as f32 + partial;
    let hover = noise(id as u64) * PI * 2.0;
    let style = world_mods();
    let cube = is_block_item(item) || item.id == 397;
    // Item Physics: no bob, flat items lie on the ground, blocks sit on it.
    // 2D Items: no bob or spin, turned to face the camera.
    let bob = match style.drops {
        0 => (age / 10.0 + hover).sin() * 0.1 + 0.1,
        // The block's base, or the flat item, a hair over the ground.
        1 if cube => -0.125,
        1 => -0.105,
        _ => 0.05,
    };
    let (lift, scale) = if item.id == 397 {
        (0.0, 1.0)
    } else if cube {
        (3.0 / 16.0, 0.25)
    } else {
        (2.0 / 16.0, 0.5)
    };
    let copies = match item.count {
        49.. => 5,
        33..=48 => 4,
        17..=32 => 3,
        2..=16 => 2,
        _ => 1,
    };
    // `RenderEntityItem` reseeds its `Random` with 187 for every item.
    let mut random = JavaRandom::new(187);
    let turn = match style.drops {
        0 => Mat4::from_rotation_y(age / 20.0 + hover),
        // Tumbling end over end while it flies, then settling square.
        1 if cube => {
            Mat4::from_rotation_y(hover) * Mat4::from_rotation_x(tumble(id, entity, age, true))
        }
        // Flat on the ground, face up, at its own angle.
        1 => {
            Mat4::from_rotation_y(hover)
                * Mat4::from_rotation_x(-PI / 2.0 + tumble(id, entity, age, false))
        }
        _ => Mat4::from_rotation_y((-style.view_yaw).to_radians()),
    };
    let mut m = Mat4::from_translation(
        position(entity, partial, origin) + Vec3::new(0.0, bob + 0.25 * scale, 0.0),
    ) * turn;
    if !cube {
        m *= Mat4::from_translation(Vec3::new(0.0, 0.0, -0.046875 * (copies - 1) as f32 * 0.5));
    }
    for copy in 0..copies {
        let mut part = m;
        // Only 3D models scatter their copies; flat ones stack in depth.
        if cube && copy > 0 {
            let mut offset = || (random.next_float() * 2.0 - 1.0) * 0.15;
            let x = offset();
            let y = offset();
            let z = offset();
            part *= Mat4::from_translation(Vec3::new(x, y, z));
        }
        part *= Mat4::from_translation(Vec3::new(0.0, lift, 0.0))
            * Mat4::from_scale(Vec3::splat(scale));
        if item.id == 397 {
            crate::head_items::mesh(out, part, item);
        } else if cube {
            registry.held_block(out, item, part);
        } else if let Some(layer) = registry.item_layer(item) {
            registry.item_mesh(
                out,
                layer,
                part * Mat4::from_translation(Vec3::splat(-0.5)),
                [1.0; 3],
            );
        }
        if !cube {
            m *= Mat4::from_translation(Vec3::new(0.0, 0.0, 0.046875));
        }
    }
}

/// A textured quad given in `arrow.png` pixels, both sides.
pub(crate) fn pixel_quad(
    out: &mut Vec<Vertex>,
    m: Mat4,
    corners: [[f32; 3]; 4],
    uv: [[f32; 2]; 4],
    layer: u32,
    color: [f32; 3],
) {
    let corners = corners.map(|p| m.transform_point3(Vec3::from(p)).to_array());
    for i in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
        out.push(Vertex {
            position: corners[i],
            uv: uv[i].map(|v| v / LAYER_SIZE as f32),
            layer,
            color,
            hurt: 0.0,
        });
    }
}

/// `RenderArrow`: a back cross and two crossed shaft planes, 0.05625 scale.
fn arrow(out: &mut Vec<Vertex>, entity: &Entity, partial: f32, origin: [i64; 3]) {
    let yaw = entity.yaw;
    let pitch = lerp(entity.previous_pitch, entity.pitch, partial);
    let m = Mat4::from_translation(position(entity, partial, origin))
        * Mat4::from_rotation_y((yaw - 90.0).to_radians())
        * Mat4::from_rotation_z(pitch.to_radians())
        * Mat4::from_scale(Vec3::splat(0.05625))
        * Mat4::from_translation(Vec3::new(-4.0, 0.0, 0.0));
    let layer = Texture::Arrow as u32;
    pixel_quad(
        out,
        m,
        [
            [-7.0, -2.0, -2.0],
            [-7.0, -2.0, 2.0],
            [-7.0, 2.0, 2.0],
            [-7.0, 2.0, -2.0],
        ],
        [[0.0, 5.0], [5.0, 5.0], [5.0, 10.0], [0.0, 10.0]],
        layer,
        [1.0; 3],
    );
    let mut plane = m;
    for _ in 0..2 {
        plane *= Mat4::from_rotation_x(PI / 2.0);
        pixel_quad(
            out,
            plane,
            [
                [-8.0, -2.0, 0.0],
                [8.0, -2.0, 0.0],
                [8.0, 2.0, 0.0],
                [-8.0, 2.0, 0.0],
            ],
            [[0.0, 0.0], [16.0, 0.0], [16.0, 5.0], [0.0, 5.0]],
            layer,
            [1.0; 3],
        );
    }
}

/// `RenderTNTPrimed` (swelling and flashing over its 80-tick fuse) and
/// `RenderFallingBlock`.
fn falling_block(
    out: &mut Vec<Vertex>,
    entity: &Entity,
    partial: f32,
    origin: [i64; 3],
    registry: &crate::terrain::Registry,
) {
    let at = position(entity, partial, origin) + Vec3::new(0.0, 0.5, 0.0);
    if entity.kind == Kind::Object(50) {
        let fuse = 80.0 - entity.age as f32;
        let left = fuse - partial + 1.0;
        let mut m = Mat4::from_translation(at);
        if left < 10.0 {
            let f = (1.0 - left / 10.0).clamp(0.0, 1.0).powi(4);
            m *= Mat4::from_scale(Vec3::splat(1.0 + f * 0.3));
        }
        let flash = (fuse as i32 / 5) % 2 == 0;
        let light = if flash {
            1.0 + (1.0 - left / 100.0).max(0.0) * 0.8
        } else {
            1.0
        };
        registry.block_model(out, horizon_world_189::BlockState(46 << 4), m, light);
    } else {
        let id = (entity.data & 4095) as u16;
        let meta = ((entity.data >> 12) & 15) as u16;
        if (1..198).contains(&id) {
            registry.block_model(
                out,
                horizon_world_189::BlockState(id << 4 | meta),
                Mat4::from_translation(at),
                1.0,
            );
        }
    }
}

/// Camera-facing sprites: `RenderSnowball` items, `RenderFireball`,
/// `RenderFish`'s bobber and `RenderXPOrb`.
fn billboard_object(
    out: &mut Vec<Vertex>,
    entity: &Entity,
    partial: f32,
    origin: [i64; 3],
    registry: &crate::terrain::Registry,
    camera: horizon_protocol_47::play::PositionLook,
) {
    let facing = Mat4::from_translation(position(entity, partial, origin))
        * Mat4::from_rotation_y((-camera.yaw).to_radians())
        * Mat4::from_rotation_x(camera.pitch.to_radians());
    let item = |id: i16, damage: i16| horizon_protocol_47::nbt::Item {
        id,
        count: 1,
        damage,
        nbt: None,
    };
    let sprite =
        |out: &mut Vec<Vertex>, layer: Option<u32>, size: f32, low: f32, color: [f32; 3]| {
            if let Some(layer) = layer {
                let (x, y0, y1) = (size / 2.0, low * size, (low + 1.0) * size);
                pixel_quad(
                    out,
                    facing,
                    [[-x, y0, 0.0], [x, y0, 0.0], [x, y1, 0.0], [-x, y1, 0.0]],
                    [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]],
                    layer,
                    color,
                );
            }
        };
    match entity.kind {
        Kind::Object(kind @ (61 | 62 | 65 | 72 | 75)) => {
            let id = match kind {
                61 => 332,
                62 => 344,
                65 => 368,
                72 => 381,
                _ => 384,
            };
            sprite(
                out,
                registry.item_layer(&item(id, 0)),
                0.25,
                -0.25,
                [1.0; 3],
            );
        }
        Kind::Object(76) => {
            // 1.8.9 RenderManager registers RenderSnowball(Items.fireworks).
            // RenderSnowball scales by 0.5; fireworks has no GROUND transform,
            // so RenderItem's centred unit quad becomes a half-block square.
            sprite(out, registry.item_layer(&item(401, 0)), 0.5, -0.5, [1.0; 3]);
        }
        Kind::Object(73) => {
            let potion = item(373, (entity.data & 0x7fff) as i16 | 16384);
            let [r, g, b, _] = crate::ui::argb(crate::tooltip::potion_color(&potion) | 0xFF00_0000);
            sprite(
                out,
                registry.sprite("potion_overlay"),
                0.25,
                -0.25,
                [r, g, b],
            );
            sprite(
                out,
                registry.sprite("potion_bottle_splash"),
                0.25,
                -0.25,
                [1.0; 3],
            );
        }
        Kind::Object(kind @ (63 | 64 | 66)) => {
            let size = if kind == 63 { 2.0 } else { 0.5 };
            sprite(
                out,
                registry.item_layer(&item(385, 0)),
                size,
                -0.25,
                [1.0; 3],
            );
        }
        Kind::Object(90) => {
            let (x, y) = (0.25, 0.25);
            pixel_quad(
                out,
                facing,
                [[-x, -y, 0.0], [x, -y, 0.0], [x, y, 0.0], [-x, y, 0.0]],
                [[8.0, 24.0], [16.0, 24.0], [16.0, 16.0], [8.0, 16.0]],
                Texture::Particles as u32,
                [1.0; 3],
            );
        }
        Kind::Orb => {
            let phase = (entity.age as f32 + partial) / 2.0;
            let red = ((phase.sin() + 1.0) * 0.5 * 255.0).floor() / 255.0;
            let blue = ((phase + 4.1887903).sin() + 1.0) * 0.1;
            let (x, y0, y1) = (0.15, -0.075, 0.225);
            pixel_quad(
                out,
                facing,
                [[-x, y0, 0.0], [x, y0, 0.0], [x, y1, 0.0], [-x, y1, 0.0]],
                [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]],
                Texture::ExperienceOrb as u32,
                [red, 1.0, blue],
            );
        }
        _ => {}
    }
}

/// `RenderPlayer.renderRightArm` for the first-person hand: the arm and
/// sleeve with `ModelBiped`'s idle sway at age zero.
pub(crate) fn first_person_arm(
    out: &mut Vec<Vertex>,
    m: Mat4,
    skin: u32,
    slim: bool,
    sleeve: bool,
) {
    let point = [-5.0, if slim { 2.5 } else { 2.0 }, 0.0];
    let right = part(m, point, [0.0, 0.0, 0.1]);
    let x = if slim { -2.0 } else { -3.0 };
    let size = [if slim { 3 } else { 4 }, 12, 4];
    add(
        out,
        right,
        cuboid(40.0, 16.0, [x, -2.0, -2.0], size),
        skin,
        [1.0; 3],
    );
    if sleeve {
        add(
            out,
            right,
            cuboid(40.0, 32.0, [x, -2.0, -2.0], size).inflated(0.25),
            skin,
            [1.0; 3],
        );
    }
}

/// Name labels as `Render.renderLivingLabel` draws them: a translucent
/// black backing and faint text seen through walls (`through`), then the
/// full text where nothing hides it (`tested`). Sneaking players get only a
/// depth-tested backing and faint text, as `RendererLivingEntity.renderName`.
pub fn nametags(
    through: &mut Vec<Vertex>,
    tested: &mut Vec<Vertex>,
    entities: &[(i32, Entity)],
    partial: f32,
    origin: [i64; 3],
    camera: horizon_protocol_47::play::PositionLook,
    font: &LabelFont<'_>,
    board: &crate::scoreboard::Scoreboard,
    own_name: &str,
    own_alias: Option<&str>,
    tnt_fuse: Option<u32>,
    in_view: &dyn Fn(&Entity) -> bool,
    tags: &Tags,
) {
    // `RendererLivingEntity.canRenderName` with team name-tag visibility.
    let own_team = board.team_of(own_name).map(|(name, _)| name);
    let below = board.slot(2);
    let look = tags.look;
    let label = |through: &mut Vec<Vertex>,
                 tested: &mut Vec<Vertex>,
                 at: Vec3,
                 text: &str,
                 sneaking: bool| {
        let f = 0.016_666_668 * 1.6;
        let matrix = Mat4::from_translation(at)
            * Mat4::from_rotation_y((-camera.yaw).to_radians())
            * Mat4::from_rotation_x(camera.pitch.to_radians())
            * Mat4::from_scale(Vec3::new(-f, -f, f));
        let faint = if sneaking {
            &mut *tested
        } else {
            &mut *through
        };
        // RenderEntity.renderLivingLabel centres on getStringWidth / 2.
        let half = font.width(text) / 2;
        // Nametags: 0 vanilla, 1 no backing, 2 no backing with a shadow.
        if look == 0 {
            label_backing(faint, matrix, half);
        }
        let start = faint.len();
        label_line(faint, matrix, text, -half as f32, font, [1.0; 3]);
        // 553648127: white at alpha 0x20; colour codes keep that alpha.
        for vertex in &mut faint[start..] {
            vertex.hurt = 32.0 / 255.0;
        }
        if !sneaking {
            if look == 2 {
                let start = tested.len();
                let shadow = matrix * Mat4::from_translation(Vec3::new(1.0, 1.0, 0.01));
                label_line(
                    tested,
                    shadow,
                    &strip_codes(text),
                    -half as f32,
                    font,
                    [0.25; 3],
                );
                for vertex in &mut tested[start..] {
                    vertex.hurt = 1.0;
                }
            }
            let start = tested.len();
            label_line(tested, matrix, text, -half as f32, font, [1.0; 3]);
            for vertex in &mut tested[start..] {
                vertex.hurt = 1.0;
            }
        }
    };
    // Labels render with their entity, so they share its frustum check.
    for (_, entity) in entities.iter().filter(|(_, entity)| in_view(entity)) {
        let distance: f64 = entity
            .position
            .iter()
            .zip(camera.position)
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        match (&entity.kind, &entity.profile) {
            (Kind::Player { .. }, profile)
                if profile.is_some() || crate::cosmetics::is_own(entity.uuid) =>
            {
                // The local player's own model (Own Nametag) may carry no
                // profile: it is named as we are.
                let player = profile.as_ref().map_or(own_name, |p| p.name.as_str());
                if entity.invisible() {
                    continue;
                }
                if let Some((team, info)) = board.team_of(player) {
                    let same = own_team == Some(team);
                    let shown = match info.name_tags.as_str() {
                        "never" => false,
                        "hideForOtherTeams" => own_team.is_none() || same,
                        "hideForOwnTeam" => own_team.is_none() || !same,
                        _ => true,
                    };
                    if !shown {
                        continue;
                    }
                }
                let range = if entity.sneaking() { 32.0 } else { 64.0 };
                if distance > range * range {
                    continue;
                }
                let sneaking = entity.sneaking();
                let mut at = position(entity, partial, origin)
                    + Vec3::new(0.0, if sneaking { 2.05 } else { 2.3 }, 0.0);
                // `renderOffsetLivingLabel`: the below-name score within ten
                // blocks, with the name raised one line.
                if let Some((objective, info)) = below
                    && distance < 100.0
                {
                    let points = board.points(objective, player).unwrap_or(0);
                    label(
                        through,
                        tested,
                        at,
                        &format!("{points} {}", info.display),
                        false,
                    );
                    at += Vec3::new(0.0, 9.0 * 1.15 * 0.016_666_668 * 1.6, 0.0);
                }
                let name = board.format(player);
                let name = match own_alias {
                    Some(alias) => crate::nick::hide_plain(&name, own_name, alias),
                    None => name,
                };
                label(through, tested, at, &name, sneaking);
                let line = Vec3::new(0.0, 9.0 * 1.15 * 0.016_666_668 * 1.6, 0.0);
                if let Some(extra) = tags.above.get(&entity.uuid) {
                    label(through, tested, at + line, extra, sneaking);
                }
                // Team View: a diamond in the team's colour over teammates.
                if let Some(team) = &tags.team
                    && team.contains(&entity.uuid)
                {
                    let lift = if tags.above.contains_key(&entity.uuid) {
                        2.0
                    } else {
                        1.0
                    };
                    let colour = board
                        .team_of(player)
                        .and_then(|(_, info)| first_colour(&info.prefix))
                        .unwrap_or([0.33, 1.0, 0.33]);
                    let f = 0.016_666_668 * 1.6;
                    let matrix = Mat4::from_translation(at + line * lift)
                        * Mat4::from_rotation_y((-camera.yaw).to_radians())
                        * Mat4::from_rotation_x(camera.pitch.to_radians())
                        * Mat4::from_scale(Vec3::new(-f, -f, f));
                    for (out, alpha) in [(&mut *through, 0.35), (&mut *tested, 1.0)] {
                        sky_shape(
                            out,
                            matrix,
                            [
                                ([0.0, -2.0], colour, alpha),
                                ([4.0, 2.5], colour, alpha),
                                ([0.0, 7.0], colour, alpha),
                                ([-4.0, 2.5], colour, alpha),
                            ],
                        );
                    }
                }
                if let Some((style, beat)) = crate::cosmetics::own_frame(entity.uuid) {
                    let f = 0.016_666_668 * 1.6;
                    let matrix = Mat4::from_translation(at)
                        * Mat4::from_rotation_y((-camera.yaw).to_radians())
                        * Mat4::from_rotation_x(camera.pitch.to_radians())
                        * Mat4::from_scale(Vec3::new(-f, -f, f));
                    name_frame(tested, matrix, font.width(&name) / 2, style, beat);
                }
            }
            (Kind::Object(50), _) if tnt_fuse.is_some() => {
                let Some(fuse) = tnt_fuse else {
                    continue;
                };
                if distance > 64.0 * 64.0 {
                    continue;
                }
                let at = position(entity, partial, origin) + Vec3::new(0.0, TNT_LABEL, 0.0);
                label(
                    through,
                    tested,
                    at,
                    &tnt_label(fuse, entity.age, partial),
                    false,
                );
            }
            (Kind::Mob(_) | Kind::Object(78), _) => {
                let Some(name) = &entity.custom_name else {
                    continue;
                };
                if !entity.name_visible || distance > 64.0 * 64.0 {
                    continue;
                }
                // `RendererLivingEntity.canRenderName`: an invisible mob shows
                // no name. Servers park an invisible, named wither in front
                // of the player for the boss-bar text (Hypixel's lobby ads);
                // its name followed the view far out. Armor stands override
                // the check (`RenderArmorStand`), so holograms still show.
                if entity.invisible() && entity.kind != Kind::Object(78) {
                    continue;
                }
                let at = position(entity, partial, origin)
                    + Vec3::new(0.0, entity.label_height() as f32, 0.0);
                label(through, tested, at, name, false);
            }
            _ => {}
        }
    }
}

/// Extra name-tag lines and markers the client adds (Levelhead, Tier
/// Tagger, Team View) and the Nametags look.
#[derive(Debug, Default)]
pub struct Tags {
    /// A line over a player's name.
    pub above: std::collections::HashMap<u128, String>,
    /// Team View: teammates to mark.
    pub team: Option<std::collections::HashSet<u128>>,
    /// Nametags: 0 vanilla, 1 clear, 2 text shadow.
    pub look: u8,
}

/// The first colour code's colour in `text`.
fn first_colour(text: &str) -> Option<[f32; 3]> {
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§'
            && let Some(code) = chars.next().and_then(|c| c.to_digit(16))
        {
            return Some(crate::ui::color_code(code as usize));
        }
    }
    None
}

/// `text` without its formatting codes.
fn strip_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// A waypoint or marker: a thin beam from the spot to the sky and a label
/// that keeps its size on screen, both seen through walls.
pub fn beacon(
    through: &mut Vec<Vertex>,
    beacon: &crate::waypoints::Beacon,
    origin: [i64; 3],
    camera: horizon_protocol_47::play::PositionLook,
    font: &LabelFont<'_>,
) {
    let local = |p: [f64; 3]| {
        Vec3::from_array(std::array::from_fn(|axis| {
            (p[axis] - origin[axis] as f64) as f32
        }))
    };
    let eye = local(camera.position);
    let base = local(beacon.at);
    let distance = (base - eye).length().max(0.5);
    let alpha = beacon.alpha.clamp(0.0, 1.0);
    // The beam turns about its own axis to face the camera.
    let beam = Mat4::from_translation(base) * Mat4::from_rotation_y((-camera.yaw).to_radians());
    let width = (distance * 0.004).clamp(0.05, 1.5);
    let top = 256.0 - beacon.at[1] as f32;
    sky_shape(
        through,
        beam,
        [
            ([-width, 0.0], beacon.colour, 0.5 * alpha),
            ([width, 0.0], beacon.colour, 0.5 * alpha),
            ([width, top.max(4.0)], beacon.colour, 0.0),
            ([-width, top.max(4.0)], beacon.colour, 0.0),
        ],
    );
    // The label a block over the spot, as big from far as from 8 blocks.
    let f = 0.016_666_668 * 1.6 * (distance / 8.0).max(1.0);
    let at = base + Vec3::new(0.0, 1.5 + distance * 0.02, 0.0);
    let m = Mat4::from_translation(at)
        * Mat4::from_rotation_y((-camera.yaw).to_radians())
        * Mat4::from_rotation_x(camera.pitch.to_radians())
        * Mat4::from_scale(Vec3::new(-f, -f, f));
    let half = font.width(&beacon.label) as f32 / 2.0;
    sky_rect(
        through,
        m,
        [-half - 3.0, -2.0, half + 3.0, 9.0],
        [0.05; 3],
        0.55 * alpha,
    );
    sky_rect(
        through,
        m,
        [-half - 3.0, 9.0, half + 3.0, 10.0],
        beacon.colour,
        alpha,
    );
    sky_text(through, m, &beacon.label, font, [1.0; 3], alpha);
}

fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + v - c, g + v - c, b + v - c]
}

/// Bob's animated nametag frame round the local player's name: a pixel
/// border lit by `style` (`cosmetics::FRAMES`), with corner gems.
fn name_frame(out: &mut Vec<Vertex>, m: Mat4, half: i32, style: u8, beat: f32) {
    // Within the hour: f32 seconds since 1970 lose their fraction.
    let t = (millis() % 3_600_000) as f32 / 1000.0;
    let (x0, y0, x1, y1) = (-half as f32 - 3.0, -3.0, half as f32 + 3.0, 10.0);
    let (w, h) = (x1 - x0, y1 - y0);
    let perimeter = 2.0 * (w + h);
    let colour = |u: f32| -> [f32; 3] {
        match style {
            1 => hsv(u + t * 0.25, 0.7, 1.0),
            2 | crate::cosmetics::FOUNDER_FRAME => {
                let shine = 1.0 - (((u - t * 0.35).rem_euclid(1.0) - 0.5).abs() * 14.0).min(1.0);
                mix3([0.95, 0.72, 0.2], [1.0, 1.0, 0.9], shine.max(0.0))
            }
            3 => mix3(
                [0.35, 0.55, 1.0],
                [0.95, 0.5, 1.0],
                0.5 + 0.5 * (u * 12.0 - t * 2.0).sin(),
            ),
            4 => {
                let glow = 0.75 + 0.25 * beat;
                let c = if ((u * perimeter / 6.0) as u32).is_multiple_of(2) {
                    [1.0, 0.25, 0.75]
                } else {
                    [0.2, 0.95, 1.0]
                };
                c.map(|v| v * glow)
            }
            _ => {
                let flick = sky_hash((u * 40.0) as u32 + (t * 12.0) as u32 * 97);
                mix3([0.9, 0.2, 0.05], [1.0, 0.8, 0.3], flick)
            }
        }
    };
    // The border, a pixel thick, in 2 px pieces so the colour can travel.
    let piece = |out: &mut Vec<Vertex>, rect: [f32; 4], along: f32| {
        sky_rect(out, m, rect, colour(along / perimeter), 1.0);
    };
    let mut x = x0;
    while x < x1 {
        let e = (x + 2.0).min(x1);
        piece(out, [x, y0, e, y0 + 1.0], x - x0);
        piece(out, [x, y1 - 1.0, e, y1], w + h + (x1 - e));
        x = e;
    }
    let mut y = y0 + 1.0;
    while y < y1 - 1.0 {
        let e = (y + 2.0).min(y1 - 1.0);
        piece(out, [x1 - 1.0, y, x1, e], w + (y - y0));
        piece(out, [x0, y, x0 + 1.0, e], 2.0 * w + h + (y1 - e));
        y = e;
    }
    // Corner gems that swell on the beat.
    let g = 1.0 + 0.6 * beat;
    for (cx, cy) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
        let c = mix3(colour((cx - x0 + cy - y0) / perimeter), [1.0; 3], 0.4);
        sky_rect(out, m, [cx - g, cy - g, cx + g, cy + g], c, 1.0);
    }
    // Neon breathes a soft halo; Ember throws sparks.
    if style == 4 {
        sky_rect(
            out,
            m,
            [x0 - 1.0, y0 - 1.0, x1 + 1.0, y0],
            [1.0, 0.4, 0.85],
            0.25,
        );
        sky_rect(
            out,
            m,
            [x0 - 1.0, y1, x1 + 1.0, y1 + 1.0],
            [0.3, 0.9, 1.0],
            0.25,
        );
    }
    if style == 5 {
        for k in 0..6u32 {
            let p = (t * 0.7 + sky_hash(k)).fract();
            let sx = x0 + sky_hash(k + 11) * w;
            let sy = y0 - p * 9.0;
            sky_rect(
                out,
                m,
                [sx - 0.5, sy - 0.5, sx + 0.5, sy + 0.5],
                [1.0, 0.75, 0.3],
                1.0 - p,
            );
        }
    }
}

/// The now-playing hologram over the local player in third person: the
/// cover, title and artist on a translucent panel with an equalizer that
/// jumps on the beat, bobbing gently.
pub fn hologram(
    out: &mut Vec<Vertex>,
    entity: &Entity,
    partial: f32,
    origin: [i64; 3],
    camera: horizon_protocol_47::play::PositionLook,
    font: &LabelFont<'_>,
) {
    let Some((holo, beat)) = crate::cosmetics::own_hologram(entity.uuid) else {
        return;
    };
    // Within the hour: f32 seconds since 1970 lose their fraction.
    let t = (millis() % 3_600_000) as f32 / 1000.0;
    let lift = if entity.sneaking() { 2.4 } else { 2.68 } + (t * 1.6).sin() * 0.025;
    let at = position(entity, partial, origin) + Vec3::new(0.0, lift, 0.0);
    // Smaller than a name tag's text: a little card over the head.
    let f = 0.016_666_668 * 0.9;
    let m = Mat4::from_translation(at)
        * Mat4::from_rotation_y((-camera.yaw).to_radians())
        * Mat4::from_rotation_x(camera.pitch.to_radians())
        * Mat4::from_scale(Vec3::new(-f, -f, f));
    let fit = |text: &str| {
        let mut s = text.to_owned();
        if font.width(&s) <= 110 {
            return s;
        }
        while !s.is_empty() && font.width(&s) > 104 {
            s.pop();
        }
        s + "..."
    };
    let (title, artist) = (fit(&holo.title), fit(&holo.artist));
    let tw = font.width(&title).max(font.width(&artist)) as f32;
    let cover = 18.0;
    let width = 4.0 + cover + 4.0 + tw + 5.0;
    let (x0, y0, x1, y1) = (-width / 2.0, -24.0, width / 2.0, 0.0);
    let back = m * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0));
    let tint = mix3(holo.accent, [0.3, 0.9, 1.0], 0.5);
    // The panel, with scanlines and an accent edge.
    sky_rect(out, back, [x0, y0, x1, y1], [0.04, 0.06, 0.1], 0.6);
    let mut y = y0;
    while y < y1 {
        sky_rect(out, back, [x0, y, x1, y + 0.5], tint, 0.07);
        y += 2.0;
    }
    sky_rect(out, m, [x0, y0, x1, y0 + 0.75], tint, 0.9);
    sky_rect(out, m, [x0, y1 - 0.75, x1, y1], tint, 0.5);
    // The cover, 32 cells across 18 px.
    let (cx, cy) = (x0 + 4.0, y0 + 3.0);
    let cell = cover / 32.0;
    if holo.pixels.len() == 32 * 32 * 3 {
        for (i, px) in holo.pixels.as_chunks::<3>().0.iter().enumerate() {
            let (gx, gy) = ((i % 32) as f32, (i / 32) as f32);
            let c = [px[0], px[1], px[2]].map(|v| f32::from(v) / 255.0);
            sky_rect(
                out,
                m,
                [
                    cx + gx * cell,
                    cy + gy * cell,
                    cx + (gx + 1.0) * cell,
                    cy + (gy + 1.0) * cell,
                ],
                c,
                0.95,
            );
        }
    } else {
        sky_rect(out, m, [cx, cy, cx + cover, cy + cover], holo.accent, 0.8);
    }
    // Title and artist.
    let tx = cx + cover + 4.0;
    for (text, row, colour, alpha) in [
        (&title, y0 + 3.0, [1.0; 3], 1.0),
        (&artist, y0 + 12.0, [0.75, 0.82, 0.9], 0.9),
    ] {
        let start = out.len();
        label_line(
            out,
            m * Mat4::from_translation(Vec3::new(0.0, row, -0.5)),
            text,
            tx,
            font,
            colour,
        );
        for vertex in &mut out[start..] {
            vertex.hurt = alpha;
        }
    }
    // The equalizer under the artist, jumping on the beat.
    for k in 0..10u32 {
        let wave = ((t * (3.0 + sky_hash(k) * 4.0) + k as f32).sin() * 0.5 + 0.5) * 0.6;
        let height = 0.6 + (wave + beat * (0.4 + 0.6 * sky_hash(k + 5))) * 2.6;
        let bx = tx + k as f32 * 2.2;
        sky_rect(
            out,
            m,
            [bx, y1 - 1.5 - height, bx + 1.4, y1 - 1.5],
            tint,
            0.9,
        );
    }
}

/// Chest kinds as the tile-entity renderer picks their texture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChestKind {
    Normal,
    Trapped,
    Ender,
}

/// `TileEntityChestRenderer`. `double` is the side the partner lies on (+X
/// or +Z), if this half draws the large model; `lid` is the eased opening,
/// 0 shut to 1 a quarter turn open (`ModelChest` turns lid and knob).
pub fn chest(
    out: &mut Vec<Vertex>,
    at: Vec3,
    facing: u8,
    kind: ChestKind,
    double: Option<bool>,
    light: f32,
    lid: f32,
) {
    let turn = [-(lid * std::f32::consts::FRAC_PI_2), 0.0, 0.0];
    let rotation: f32 = match facing {
        2 => 180.0,
        4 => 90.0,
        5 => -90.0,
        _ => 0.0,
    };
    let mut matrix = Mat4::from_translation(at + Vec3::new(0.0, 1.0, 1.0))
        * Mat4::from_scale(Vec3::new(1.0, -1.0, -1.0))
        * Mat4::from_translation(Vec3::splat(0.5));
    if double == Some(true) && facing == 2 {
        matrix *= Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0));
    }
    if double == Some(false) && facing == 5 {
        matrix *= Mat4::from_translation(Vec3::new(0.0, 0.0, -1.0));
    }
    matrix *=
        Mat4::from_rotation_y(rotation.to_radians()) * Mat4::from_translation(Vec3::splat(-0.5));
    let tint = [light; 3];
    let (texture, width) = match (kind, double.is_some()) {
        (ChestKind::Ender, _) => (Texture::Ender, 14u8),
        (ChestKind::Normal, false) => (Texture::Chest, 14),
        (ChestKind::Trapped, false) => (Texture::Trapped, 14),
        (ChestKind::Normal, true) => (Texture::ChestDouble, 30),
        (ChestKind::Trapped, true) => (Texture::TrappedDouble, 30),
    };
    let knob_x = if width == 30 { 16.0 } else { 8.0 };
    add(
        out,
        part(matrix, [1.0, 7.0, 15.0], turn),
        cuboid(0.0, 0.0, [0.0, -5.0, -14.0], [width, 5, 14]),
        texture,
        tint,
    );
    add(
        out,
        part(matrix, [knob_x, 7.0, 15.0], turn),
        cuboid(0.0, 0.0, [-1.0, -2.0, -15.0], [2, 4, 1]),
        texture,
        tint,
    );
    add(
        out,
        part(matrix, [1.0, 6.0, 1.0], [0.0; 3]),
        cuboid(0.0, 19.0, [0.0, 0.0, 0.0], [width, 10, 14]),
        texture,
        tint,
    );
}

/// `FontRenderer` glyph advances from `ascii.png`, as `readFontTexture`.
pub fn glyph_widths(font: &[u8], width: u32) -> [u8; 256] {
    let mut widths = [0u8; 256];
    let cell = (width / 16) as usize;
    for (code, slot) in widths.iter_mut().enumerate() {
        let (cx, cy) = (code % 16 * cell, code / 16 * cell);
        let mut last = 0;
        for x in (0..cell).rev() {
            let opaque = (0..cell).any(|y| {
                let index = ((cy + y) * width as usize + cx + x) * 4 + 3;
                font.get(index).is_some_and(|&alpha| alpha > 0)
            });
            if opaque {
                last = x + 1;
                break;
            }
        }
        *slot = if code == 32 { 4 } else { (last + 1) as u8 };
    }
    widths
}

/// The glint texture's share of an entity layer (64 of 128 pixels): the
/// glint shader wraps coordinates into it.
const GLINT_SPAN: f32 = 64.0 / LAYER_SIZE as f32;

/// `ItemStack.hasEffect`: enchanted stacks, enchanted books with stored
/// enchantments, enchanted golden apples, potions with effects (damage
/// effect bits or custom effects), bottles o' enchanting and nether stars.
/// World Visuals and Shiny Pots, as this frame has them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldMods {
    /// Potions draw their glint twice as strong.
    pub shiny_pots: bool,
    /// Dropped items: 0 vanilla, 1 Item Physics, 2 2D Items.
    pub drops: u8,
    /// The camera's yaw, which 2D Items face.
    pub view_yaw: f32,
    /// 3D Skins: skin layers as voxels on nearby players.
    pub skin_3d: bool,
    /// The camera's position, for 3D Skins' range.
    pub eye: [f64; 3],
    /// Living Faces: players blink and wince.
    pub faces: bool,
}

/// Living Faces: whether a player's eyes are shut this frame, blinking
/// (every 3.5 to 5 seconds for an eighth of a second, each player on their
/// own rhythm) or wincing while hurt.
pub(crate) fn eyes_shut(uuid: u128, millis: u64, hurt: bool) -> bool {
    // Captures: BOB_SMOKE_BLINK shuts every eye.
    static SHUT: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("BOB_SMOKE_BLINK").is_some());
    if hurt || *SHUT {
        return true;
    }
    let seed = (uuid as u64) ^ ((uuid >> 64) as u64);
    let period = 3500 + seed % 1500;
    (millis + seed % period) % period < 125
}

static WORLD_MODS: std::sync::Mutex<WorldMods> = std::sync::Mutex::new(WorldMods {
    shiny_pots: false,
    drops: 0,
    view_yaw: 0.0,
    faces: false,
    skin_3d: false,
    eye: [0.0; 3],
});

pub fn set_world_mods(mods: WorldMods) {
    if let Ok(mut slot) = WORLD_MODS.lock() {
        *slot = mods;
    }
}

pub fn world_mods() -> WorldMods {
    WORLD_MODS.lock().map(|m| *m).unwrap_or_default()
}

/// Glint passes for an item: Shiny Pots doubles potions'.
pub fn glint_passes(item: &horizon_protocol_47::nbt::Item) -> usize {
    if item.id == 373 && world_mods().shiny_pots {
        2
    } else {
        1
    }
}

pub fn has_glint(item: &horizon_protocol_47::nbt::Item) -> bool {
    let list = |name: &str| {
        item.nbt
            .as_ref()
            .and_then(|tag| tag.get(name))
            .is_some_and(|tag| !tag.as_list().is_empty())
    };
    match item.id {
        403 => list("StoredEnchantments") || list("ench"),
        322 => item.damage > 0 || list("ench"),
        373 => item.damage & 15 != 0 || list("CustomPotionEffects") || list("ench"),
        384 | 399 => true,
        _ => list("ench"),
    }
}

/// `Minecraft.getSystemTime`: milliseconds that drive the item glint.
pub fn millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64)
}

/// Glint Color: the enchantment glint's colour as 0xRRGGBB, vanilla's
/// 0x8040CC unless chosen otherwise; items, armour and icons all read it.
static GLINT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x8040CC);

pub fn set_glint(rgb: u32) {
    GLINT.store(rgb & 0xFF_FFFF, std::sync::atomic::Ordering::Relaxed);
}

pub fn glint() -> u32 {
    GLINT.load(std::sync::atomic::Ordering::Relaxed)
}

/// The glint colour as 0..1 channels.
fn glint_rgb() -> [f32; 3] {
    channels(glint())
}

/// 0xRRGGBB as 0..1 channels.
fn channels(c: u32) -> [f32; 3] {
    [c >> 16, c >> 8, c].map(|v| (v & 0xFF) as f32 / 255.0)
}

/// `RenderItem.renderEffect` over an item's vertices: two additive passes
/// of the glint texture in colour 0x8040CC, its coordinates the vertices'
/// atlas coordinates (a 1024x512 items atlas) scaled by 8, scrolled by the
/// clock and turned -50 and 10 degrees.
pub fn item_glint(out: &mut Vec<Vertex>, item: &[Vertex], layer: u32, millis: u64) {
    let passes = [
        ((millis % 3000) as f32 / 3000.0 / 8.0, -50f32),
        (-((millis % 4873) as f32 / 4873.0 / 8.0), 10f32),
    ];
    for (scroll, degrees) in passes {
        let (sin, cos) = degrees.to_radians().sin_cos();
        for vertex in item {
            let pixel = [
                vertex.uv[0] * LAYER_SIZE as f32,
                vertex.uv[1] * LAYER_SIZE as f32,
            ];
            let [u, v] = [pixel[0] / 1024.0, pixel[1] / 512.0];
            let rotated = [u * cos - v * sin + scroll, u * sin + v * cos];
            out.push(Vertex {
                uv: rotated.map(|c| c * 8.0),
                layer,
                color: glint_rgb(),
                hurt: GLINT_SPAN,
                ..*vertex
            });
        }
    }
}

/// The inspect's extra pass uses the real enchantment glint texture and
/// the same depth-equal item geometry. The signed band coordinate in
/// `hurt` lets the fragment shader interpolate a continuous diagonal sweep.
pub fn inspect_glint(out: &mut Vec<Vertex>, item: &[Vertex], layer: u32, progress: f32) {
    let diagonal = |v: &Vertex| v.uv[0] * 0.42 - v.uv[1];
    let (first, last) = item
        .iter()
        .map(diagonal)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), u| {
            (lo.min(u), hi.max(u))
        });
    let width = (last - first).max(1.0 / LAYER_SIZE as f32);
    let color = glint_rgb().map(|c| 0.45 + 0.55 * c);
    out.extend(item.iter().map(|v| {
        let at = (diagonal(v) - first) / width;
        Vertex {
            uv: [at * 0.9 - progress * 0.65, v.uv[0] * 5.0 + v.uv[1] * 3.0],
            layer,
            color,
            hurt: -2.0 + at - progress,
            ..*v
        }
    }));
}

/// `LayerArmorBase.renderGlint` over an armour piece's vertices: two
/// additive passes at 0.76 of (0.5, 0.25, 0.8), coordinates in the 64x32
/// armour texture scaled by a third, turned 30 and -30 degrees and
/// scrolled by entity age.
fn armor_glint(out: &mut Vec<Vertex>, armor: &[Vertex], layer: u32, age: f32) {
    for pass in 0..2 {
        let (sin, cos) = (30.0 - pass as f32 * 60.0).to_radians().sin_cos();
        let scroll = age * (0.001 + pass as f32 * 0.003) * 20.0;
        for vertex in armor {
            let u = vertex.uv[0] * LAYER_SIZE as f32 / 64.0;
            let v = vertex.uv[1] * LAYER_SIZE as f32 / 32.0 + scroll;
            out.push(Vertex {
                uv: [(u * cos - v * sin) / 3.0, (u * sin + v * cos) / 3.0],
                layer,
                color: glint_rgb().map(|c| c * 0.76),
                hurt: GLINT_SPAN,
                ..*vertex
            });
        }
    }
}

/// `EntityPickupFX`: over three ticks an item being collected moves from
/// where it lay toward the collector's feet plus half a block, along the
/// square of the progress. None when nothing is collecting it.
fn pickup(
    entity: &Entity,
    entities: &[(i32, Entity)],
    partial: f32,
    angler: Option<&Angler>,
) -> Option<[f64; 3]> {
    let (collector, ticks) = entity.collector?;
    let p = f64::from(partial);
    let mut target = match angler.filter(|own| own.id == collector) {
        Some(own) => [own.eye[0], own.eye[1] - 1.62, own.eye[2]],
        None => {
            let (_, other) = entities.iter().find(|(id, _)| *id == collector)?;
            std::array::from_fn(|axis| {
                other.previous[axis] + (other.position[axis] - other.previous[axis]) * p
            })
        }
    };
    target[1] += 0.5;
    let f = ((f64::from(ticks) + p) / 3.0).min(1.0);
    let f = f * f;
    Some(std::array::from_fn(|axis| {
        entity.position[axis] + (target[axis] - entity.position[axis]) * f
    }))
}

/// The local player, for a line from their own fishing rod.
pub struct Angler {
    pub id: i32,
    pub eye: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Arm swing progress, 0 to 1.
    pub swing: f32,
}

/// `Vec3.rotatePitch`.
fn rotate_pitch(v: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    Vec3::new(v.x, v.y * cos + v.z * sin, v.z * cos - v.y * sin)
}

/// `Vec3.rotateYaw`.
fn rotate_yaw(v: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    Vec3::new(v.x * cos + v.z * sin, v.y, v.z * cos - v.x * sin)
}

/// `RenderFish`'s line: 16 black segments from the rod tip to the bobber,
/// as line-list pairs. The local player's line starts beside the camera;
/// another player's starts at their right hand, from body yaw.
pub fn fishing_lines(
    out: &mut Vec<Vertex>,
    entities: &[(i32, Entity)],
    partial: f32,
    origin: [i64; 3],
    angler: Option<&Angler>,
) {
    let to_radians = PI / 180.0;
    for (_, bobber) in entities {
        if bobber.kind != Kind::Object(90) {
            continue;
        }
        let owner = bobber.data;
        let (start, lift) = if let Some(own) = angler.filter(|own| own.id == owner) {
            let swing = (own.swing.sqrt() * PI).sin();
            let mut v = Vec3::new(-0.36, 0.03, 0.35);
            v = rotate_pitch(v, -own.pitch * to_radians);
            v = rotate_yaw(v, -own.yaw * to_radians);
            v = rotate_yaw(v, swing * 0.5);
            v = rotate_pitch(v, -swing * 0.7);
            let eye = Vec3::new(
                (own.eye[0] - origin[0] as f64) as f32,
                (own.eye[1] - origin[1] as f64) as f32,
                (own.eye[2] - origin[2] as f64) as f32,
            );
            (eye + v, 0.0)
        } else if let Some((_, player)) = entities
            .iter()
            .find(|(id, entity)| *id == owner && matches!(entity.kind, Kind::Player { .. }))
        {
            let body = lerp_angle(player.previous_body_yaw, player.body_yaw, partial) * to_radians;
            let (sin, cos) = body.sin_cos();
            let eye_height = if player.sneaking() { 1.54 } else { 1.62 };
            let feet = position(player, partial, origin);
            let start = Vec3::new(
                feet.x - cos * 0.35 - sin * 0.8,
                feet.y + eye_height - 0.45,
                feet.z - sin * 0.35 + cos * 0.8,
            );
            (start, if player.sneaking() { -0.1875 } else { 0.0 })
        } else {
            continue;
        };
        let at = position(bobber, partial, origin);
        let delta = Vec3::new(
            start.x - at.x,
            start.y - (at.y + 0.25) + lift,
            start.z - at.z,
        );
        let point = |step: u32| {
            let f = step as f32 / 16.0;
            Vec3::new(
                at.x + delta.x * f,
                at.y + delta.y * (f * f + f) * 0.5 + 0.25,
                at.z + delta.z * f,
            )
        };
        for step in 0..16 {
            for end in [point(step), point(step + 1)] {
                out.push(Vertex {
                    position: end.to_array(),
                    uv: [0.0; 2],
                    layer: u32::MAX,
                    color: [0.0; 3],
                    hurt: 1.0,
                });
            }
        }
    }
}

/// `FontRenderer.getStringWidth` over ascii glyphs, skipping `§` codes.
/// What world labels draw text with: `ascii.png`'s advances, the unicode
/// glyph sizes and the unicode pages resident in entity layers.
pub struct LabelFont<'a> {
    pub widths: &'a [u8; 256],
    /// `glyph_sizes.bin`.
    pub sizes: &'a [u8],
    /// Resident pages: page and entity layer.
    pub pages: &'a [(u8, u32)],
}

impl LabelFont<'_> {
    /// `FontRenderer.getCharWidth`: ascii advances, or a unicode glyph's
    /// columns halved plus one (a last column past 7 counts the full 16).
    fn char_width(&self, c: char) -> i32 {
        if c == ' ' {
            return 4;
        }
        if let Some(index) = crate::ui::ascii_index(c) {
            return i32::from(self.widths[index]);
        }
        let size = self.sizes.get(c as usize).copied().unwrap_or(0);
        if size == 0 {
            return 0;
        }
        let (mut first, mut last) = (i32::from(size >> 4), i32::from(size & 15));
        if last > 7 {
            last = 15;
            first = 0;
        }
        (last + 1 - first) / 2 + 1
    }

    /// `getStringWidth`, with its quirk: a colour code does not end bold.
    pub fn width(&self, text: &str) -> i32 {
        let (mut total, mut bold) = (0, false);
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '§' {
                match chars.next().map(|c| c.to_ascii_lowercase()) {
                    Some('l') => bold = true,
                    Some('r') => bold = false,
                    _ => {}
                }
                continue;
            }
            let width = self.char_width(c);
            total += width + i32::from(bold && width > 0);
        }
        total
    }

    fn layer(&self, page: u8) -> Option<u32> {
        self.pages
            .iter()
            .find(|(resident, _)| *resident == page)
            .map(|(_, layer)| *layer)
    }
}

/// One sky vertex: untextured (the label pass's solid colour) unless it
/// comes from `label_line`; `hurt` carries its alpha.
fn sky_vertex(m: Mat4, x: f32, y: f32, colour: [f32; 3], alpha: f32) -> Vertex {
    Vertex {
        position: m.transform_point3(Vec3::new(x, y, 0.0)).to_array(),
        uv: [0.0; 2],
        layer: u32::MAX,
        color: colour,
        hurt: alpha,
    }
}

/// A solid four-cornered shape in label pixels (corners clockwise from top
/// left), each corner with its own colour and alpha.
fn sky_shape(out: &mut Vec<Vertex>, m: Mat4, corners: [([f32; 2], [f32; 3], f32); 4]) {
    for i in [0, 1, 2, 0, 2, 3] {
        let ([x, y], colour, alpha) = corners[i];
        out.push(sky_vertex(m, x, y, colour, alpha));
    }
}

fn sky_rect(
    out: &mut Vec<Vertex>,
    m: Mat4,
    [x0, y0, x1, y1]: [f32; 4],
    colour: [f32; 3],
    alpha: f32,
) {
    sky_shape(
        out,
        m,
        [
            ([x0, y0], colour, alpha),
            ([x1, y0], colour, alpha),
            ([x1, y1], colour, alpha),
            ([x0, y1], colour, alpha),
        ],
    );
}

/// Text centred on x = 0 in label pixels.
fn sky_text(
    out: &mut Vec<Vertex>,
    m: Mat4,
    text: &str,
    font: &LabelFont<'_>,
    colour: [f32; 3],
    alpha: f32,
) {
    let half = font.width(text) / 2;
    let start = out.len();
    label_line(out, m, text, -half as f32, font, colour);
    for vertex in &mut out[start..] {
        vertex.hurt = alpha;
    }
}

/// A chat bubble around a line of label text (y 0..8): `half` wide each side
/// of centre, corners stepped a pixel in, a tail at the bottom of `right`'s
/// side. Rows never overlap, so a translucent bubble stays even.
fn chat_bubble(
    out: &mut Vec<Vertex>,
    m: Mat4,
    half: f32,
    right: bool,
    colour: [f32; 3],
    alpha: f32,
) {
    let (x0, x1, y0, y1) = (-half, half, -3.0, 10.5);
    for [a, b, c, d] in [
        [x0 + 2.0, y0, x1 - 2.0, y0 + 1.0],
        [x0 + 1.0, y0 + 1.0, x1 - 1.0, y0 + 2.0],
        [x0, y0 + 2.0, x1, y1 - 2.0],
        [x0 + 1.0, y1 - 2.0, x1 - 1.0, y1 - 1.0],
        [x0 + 2.0, y1 - 1.0, x1 - 2.0, y1],
    ] {
        sky_rect(out, m, [a, b, c, d], colour, alpha);
    }
    // The tail: the corner filled in, then two steps out and down.
    let (edge, o) = if right { (x1, 1.0) } else { (x0, -1.0) };
    for [a, b, top, bottom] in [
        [edge - o, edge, y1 - 2.0, y1 - 1.0],
        [edge - 2.0 * o, edge + o, y1 - 1.0, y1],
        [edge, edge + 2.0 * o, y1, y1 + 1.0],
    ] {
        sky_rect(out, m, [a.min(b), top, a.max(b), bottom], colour, alpha);
    }
}

/// A small deterministic hash in 0..1, for star fields and spark angles.
fn sky_hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Lyrics hung in the sky (`lyrics::WorldLine`): the line (whole, or word by
/// word), the next one smaller under it, and the optional stage around it —
/// aurora, the cover as a map-style billboard, a constellation, a line-end
/// flourish and the previous line rising or breaking apart. All of it sits
/// `SKY_DISTANCE` blocks out along the line's compass direction and height,
/// turned to face the eye and depth-tested so terrain and players pass in front.
pub fn sky_lyric(
    tested: &mut Vec<Vertex>,
    line: &crate::lyrics::WorldLine,
    camera: horizon_protocol_47::play::PositionLook,
    origin: [i64; 3],
    font: &LabelFont<'_>,
) {
    const SKY_DISTANCE: f32 = 28.0;
    let eye = Vec3::from_array(std::array::from_fn(|axis| {
        (camera.position[axis] - origin[axis] as f64) as f32
    }));
    let f = line.scale;
    // Label-pixel space at a compass direction and height: x right, y down.
    let place = |yaw: f32, elevation: f32, distance: f32| {
        let (y, u) = (yaw.to_radians(), elevation.to_radians());
        // Yaw 0 faces +Z and 90 faces -X, as for the player.
        let dir = Vec3::new(-y.sin() * u.cos(), u.sin(), y.cos() * u.cos());
        Mat4::from_translation(eye + dir * distance)
            * Mat4::from_rotation_y((-yaw).to_radians())
            * Mat4::from_rotation_x((-elevation).to_radians())
            * Mat4::from_scale(Vec3::new(-f, -f, f))
    };
    let (anchor_yaw, anchor_elevation) = line.moon.unwrap_or((line.yaw, line.elevation));
    let at = |distance: f32| place(anchor_yaw, anchor_elevation, distance);
    let shift = |x: f32, y: f32| Mat4::from_translation(Vec3::new(x, y, 0.0));
    let t = line.time;
    let pulse = line.pulse;
    let space = font.width(" ") as f32;
    // Moon: the ring the words follow, just outside the moon's disc (vanilla
    // draws it 20 wide at 100 away), in label pixels.
    let ring = line.moon.map(|_| SKY_DISTANCE * 0.2 / f + 9.0);
    // A long line widens the ring so it spans at most ~130 degrees.
    let ring = ring.map(|r| {
        let words: f32 = line
            .words
            .iter()
            .map(|w| font.width(&w.text) as f32)
            .sum::<f32>()
            + font.width(" ") as f32 * line.words.len().saturating_sub(1) as f32;
        r.max(words * 1.08 / 2.3)
    });
    let widths: Vec<f32> = line
        .words
        .iter()
        .map(|w| font.width(&w.text) as f32)
        .collect();
    let total = if line.words.is_empty() {
        font.width(&line.text) as f32
    } else {
        widths.iter().sum::<f32>() + space * widths.len().saturating_sub(1) as f32
    };
    let (left, right) = (-total / 2.0, total / 2.0);
    // Messages: bubbles hang toward their side of a chat column.
    const COLUMN: f32 = 90.0;
    let lean = match &line.bubbles {
        Some((_, true, _)) => (COLUMN - total / 2.0 - 5.0).max(0.0),
        Some((_, false, _)) => (-COLUMN + total / 2.0 + 5.0).min(0.0),
        None => 0.0,
    };

    // Aurora: a ribbon of the two colours waving behind the line.
    if let Some((a, b, strength)) = line.aurora {
        let m = at(SKY_DISTANCE + 1.5);
        let (x0, x1) = (left - 40.0, right + 40.0);
        let steps = (((x1 - x0) / 6.0).ceil() as usize).max(1);
        let edge = |x: f32| {
            let mid = -4.0 + (x * 0.035 + t * 0.7).sin() * 4.0;
            let half = 14.0 + (x * 0.06 - t * 1.1).sin() * 4.0 + 3.0 * pulse;
            let fade = (1.0 - ((x - (x0 + x1) / 2.0) / ((x1 - x0) / 2.0)).abs())
                .max(0.0)
                .powf(0.6);
            (mid, half, fade)
        };
        for s in 0..steps {
            let (xa, xb) = (
                x0 + (x1 - x0) * s as f32 / steps as f32,
                x0 + (x1 - x0) * (s + 1) as f32 / steps as f32,
            );
            let (ma, ha, fa) = edge(xa);
            let (mb, hb, fb) = edge(xb);
            let ca = mix3(a, b, (s as f32 / steps as f32 + t * 0.05).fract());
            let cb = mix3(a, b, ((s + 1) as f32 / steps as f32 + t * 0.05).fract());
            let peak = 0.5 * strength * line.alpha * (1.0 + 0.6 * pulse);
            // Upper half fades up to nothing, lower half fades down.
            sky_shape(
                tested,
                m,
                [
                    ([xa, ma - ha], ca, 0.0),
                    ([xb, mb - hb], cb, 0.0),
                    ([xb, mb], cb, peak * fb),
                    ([xa, ma], ca, peak * fa),
                ],
            );
            sky_shape(
                tested,
                m,
                [
                    ([xa, ma], ca, peak * fa),
                    ([xb, mb], cb, peak * fb),
                    ([xb, mb + hb * 0.6], cb, 0.0),
                    ([xa, ma + ha * 0.6], ca, 0.0),
                ],
            );
        }
    }

    // The cover as a Minecraft map in a parchment frame beside the line,
    // gently bobbing, or hung large and faint behind it as a backdrop.
    if let Some((pixels, placement)) = &line.cover {
        let behind = *placement == 3;
        let side: f32 = if behind { 72.0 } else { 24.0 };
        let bob = (t * 0.8).sin();
        let (cx, cy) = match placement {
            // Side maps hang a little below the line's ends, clear of the
            // smaller next line centred underneath.
            1 => (left - 8.0 - side / 2.0, 10.0 + bob),
            2 => (right + 8.0 + side / 2.0, 10.0 + bob),
            _ => (0.0, 2.0 + bob * 0.5),
        };
        // A side map gets its own compass angle (as Arc words do), so it
        // faces the eye square-on instead of skewing at the line's edge.
        let angle = (cx * f / SKY_DISTANCE).to_degrees();
        let frame = |distance: f32| place(line.yaw + angle, line.elevation, distance);
        let back = if behind { 2.2 } else { 0.0 };
        let fill = line.alpha * if behind { 0.3 } else { 1.0 };
        let (x0, y0) = (-side / 2.0, cy - side / 2.0);
        if !behind {
            sky_rect(
                tested,
                frame(SKY_DISTANCE + 0.3),
                [x0 - 2.0, y0 - 2.0, x0 + side + 2.0, y0 + side + 2.0],
                [0.83, 0.75, 0.58],
                line.alpha * 0.95,
            );
            sky_rect(
                tested,
                frame(SKY_DISTANCE + 0.32),
                [x0 - 2.6, y0 - 2.6, x0 + side + 2.6, y0 + side + 2.6],
                [0.32, 0.24, 0.16],
                line.alpha * 0.9,
            );
        }
        let cell = side / 32.0;
        for (i, px) in pixels.as_chunks::<3>().0.iter().enumerate() {
            let (gx, gy) = ((i % 32) as f32, (i / 32) as f32);
            let colour = [px[0], px[1], px[2]].map(|c| f32::from(c) / 255.0);
            sky_rect(
                tested,
                frame(SKY_DISTANCE + 0.28 + back),
                [
                    x0 + gx * cell,
                    y0 + gy * cell,
                    x0 + (gx + 1.0) * cell,
                    y0 + (gy + 1.0) * cell,
                ],
                colour,
                fill,
            );
        }
    }

    // Constellation: a field of twinkling stars, and a star over every word
    // joined to the previous sung one.
    if line.stars != 0 {
        let m = at(SKY_DISTANCE + 0.8);
        for i in 0..28u32 {
            let x = left - 30.0 + sky_hash(i) * (total + 60.0);
            let y = -26.0 + sky_hash(i + 101) * 44.0;
            let size =
                0.5 + sky_hash(i + 202) * 0.7 + (t * 2.3 + i as f32).sin() * 0.25 + 0.5 * pulse;
            let alpha = line.alpha
                * (0.35 + 0.35 * (t * 1.7 + i as f32 * 1.3).sin().abs() + 0.3 * pulse).min(1.0);
            sky_rect(
                tested,
                m,
                [x - size, y - size, x + size, y + size],
                [0.92, 0.94, 1.0],
                alpha,
            );
        }
        let mut x = left;
        let mut last: Option<[f32; 2]> = None;
        for (i, (word, &width)) in line.words.iter().zip(&widths).enumerate() {
            // Each word's star sits at its own height, so the links zigzag
            // like a constellation rather than ruling a line over the text.
            let star = [
                x + width / 2.0 + word.dx,
                -7.0 - sky_hash(i as u32 + 300) * 6.0 - word.dy,
            ];
            x += width + space;
            if word.alpha < 0.6 {
                continue;
            }
            let size = 1.1 + 0.4 * (t * 3.0 + i as f32).sin() + 0.5 * pulse;
            sky_rect(
                tested,
                m,
                [
                    star[0] - size,
                    star[1] - size,
                    star[0] + size,
                    star[1] + size,
                ],
                mix3(word.color, [1.0; 3], 0.5),
                line.alpha * word.alpha,
            );
            if let Some(prev) = last {
                // A thin line: a quad along the segment, 0.35 px thick.
                let (dx, dy) = (star[0] - prev[0], star[1] - prev[1]);
                let len = dx.hypot(dy).max(0.001);
                let (nx, ny) = (-dy / len * 0.35, dx / len * 0.35);
                let c = [0.85, 0.9, 1.0];
                let a = line.alpha * 0.35;
                sky_shape(
                    tested,
                    m,
                    [
                        ([prev[0] + nx, prev[1] + ny], c, a),
                        ([star[0] + nx, star[1] + ny], c, a),
                        ([star[0] - nx, star[1] - ny], c, a),
                        ([prev[0] - nx, prev[1] - ny], c, a),
                    ],
                );
            }
            last = Some(star);
        }
    }

    // Moon: a faint ring of motes around the moon, breathing on the beat.
    if let Some(r) = ring {
        let m = at(SKY_DISTANCE + 0.6);
        for k in 0..40u32 {
            let a = k as f32 / 40.0 * std::f32::consts::TAU + t * 0.05;
            let rr = r - 4.0 + sky_hash(k) * 2.0;
            let (x, y) = (a.cos() * rr, a.sin() * rr);
            let size = 0.35 + 0.3 * pulse;
            let alpha = line.alpha * (0.2 + 0.2 * (t * 1.3 + k as f32).sin().abs());
            sky_rect(
                tested,
                m,
                [x - size, y - size, x + size, y + size],
                [0.9, 0.93, 1.0],
                alpha,
            );
        }
    }

    // Messages: the line as a chat bubble, earlier lines stacked above it,
    // each farther back and tipped away like a thread scrolling into the sky.
    if let Some((history, side, age)) = &line.bubbles {
        let ease = |q: f32| {
            let q = q.clamp(0.0, 1.0);
            1.0 - (1.0 - q).powi(3)
        };
        // Pop in with a little overshoot.
        let q = (age / 0.3).min(1.0);
        let pop = 1.0 + 2.70158 * (q - 1.0).powi(3) + 1.70158 * (q - 1.0).powi(2);
        let slide = 15.0 * (1.0 - ease(age / 0.35));
        let colour = |right: bool| {
            if right {
                [0.04, 0.5, 1.0]
            } else {
                [0.24, 0.24, 0.27]
            }
        };
        let current = at(SKY_DISTANCE + 0.4)
            * shift(lean, 3.75)
            * Mat4::from_scale(Vec3::new(pop, pop, 1.0))
            * shift(0.0, -3.75);
        chat_bubble(
            tested,
            current,
            total / 2.0 + 5.0,
            *side,
            colour(*side),
            line.alpha * 0.92,
        );
        for (n, (text, right)) in history.iter().enumerate() {
            let n = n as f32 + 1.0;
            let width = font.width(text) as f32;
            let half = width / 2.0 + 5.0;
            let cx = if *right {
                (COLUMN - half).max(0.0)
            } else {
                (-COLUMN + half).min(0.0)
            };
            let fade = line.alpha * (0.85 - 0.22 * n) * ease(age / 0.2 + 0.6);
            let m = at(SKY_DISTANCE + 0.4 + n * 4.0)
                * shift(cx, -n * 15.0 + slide)
                * Mat4::from_rotation_x(-0.2 * n)
                * Mat4::from_scale(Vec3::splat(0.92f32.powf(n)));
            chat_bubble(tested, m, half, *right, colour(*right), fade * 0.92);
            sky_text(
                tested,
                m * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.1 / f)),
                text,
                font,
                [0.97; 3],
                fade,
            );
        }
    }

    // Weather: golden hour runs the line from gold to rose (`u` 0..1 across
    // it); rain cools it and drops gather under the letters and fall away.
    let tint = |colour: [f32; 3], u: f32| {
        let mut colour = colour;
        if line.sunset > 0.0 {
            let glow = mix3([1.0, 0.8, 0.38], [1.0, 0.45, 0.6], u.clamp(0.0, 1.0));
            colour = mix3(colour, glow, 0.7 * line.sunset);
        }
        if line.rain > 0.0 {
            colour = mix3(colour, [0.72, 0.86, 1.0], 0.2 * line.rain);
        }
        colour
    };
    let drips = |out: &mut Vec<Vertex>, m: Mat4, x0: f32, width: f32, alpha: f32| {
        if line.rain <= 0.0 || t <= 0.0 {
            return;
        }
        let drops = (width / 6.0).ceil().max(1.0) as u32;
        let seed = (x0 * 7.0) as i32 as u32;
        for k in 0..drops {
            let h = sky_hash(seed.wrapping_add(k * 13));
            let phase = (t * (0.6 + h * 0.5) + h * 7.0).fract();
            let x = x0 + (k as f32 + 0.5) * width / drops as f32 + (h - 0.5) * 2.0;
            let y = 8.5 + phase * phase * 18.0;
            let length = 1.5 + phase * 2.5;
            sky_rect(
                out,
                m,
                [x - 0.35, y, x + 0.35, y + length],
                [0.7, 0.84, 1.0],
                alpha * line.rain * (1.0 - phase) * 0.8,
            );
        }
    };

    if line.words.is_empty() {
        drips(tested, at(SKY_DISTANCE - 0.05), left, total, line.alpha);
        // A shadow a pixel down-right and a little farther, as the font's own.
        sky_text(
            tested,
            at(SKY_DISTANCE) * shift(1.0, 1.0),
            &line.text,
            font,
            [0.12; 3],
            line.alpha * 0.5,
        );
        if line.sunset > 0.02 {
            // Word by word, so the golden-hour gradient runs across the line.
            let mut x = -(font.width(&line.text) as f32) / 2.0;
            for (i, part) in line.text.split(' ').enumerate() {
                if i > 0 {
                    x += space;
                }
                let width = font.width(part) as f32;
                let u = (x + width / 2.0 - left) / total.max(1.0);
                sky_text(
                    tested,
                    at(SKY_DISTANCE - 0.1) * shift(x + width / 2.0, 0.0),
                    part,
                    font,
                    tint(line.color, u),
                    line.alpha,
                );
                x += width;
            }
        } else {
            sky_text(
                tested,
                at(SKY_DISTANCE - 0.1),
                &line.text,
                font,
                tint(line.color, 0.5),
                line.alpha,
            );
        }
    } else {
        // Word by word: each placed where the whole line would put it, then
        // moved, scaled and rolled about its own centre.
        let mut x = left;
        for (word, &width) in line.words.iter().zip(&widths) {
            let centre = x + width / 2.0;
            x += width + space;
            if word.alpha <= 0.0 || word.text.is_empty() {
                continue;
            }
            // Arc: the word gets its own compass angle (its arc length over the
            // sky distance) and dips a little toward the ends, like a banner.
            // 10% extra spacing: each word faces the eye, so neighbours on a
            // curve otherwise touch at their inner corners.
            let (yaw, elevation, across) = if line.arc {
                let angle = (centre * 1.1 * f / SKY_DISTANCE).to_degrees();
                (
                    line.yaw + angle,
                    line.elevation - angle * angle * 0.003,
                    0.0,
                )
            } else {
                (anchor_yaw, anchor_elevation, centre + lean)
            };
            // Moon: along the ring's lower half, like a smile under it,
            // each word turned to follow the curve.
            let (across, down, roll) = match ring {
                Some(r) => {
                    let a = (centre * 1.08 / r).clamp(-1.4, 1.4);
                    (a.sin() * r, a.cos() * r - 4.0, -a)
                }
                None => (across, 0.0, 0.0),
            };
            let pose = |distance: f32, offset: f32| {
                place(yaw, elevation, distance)
                    * shift(offset, offset)
                    * shift(across + word.dx, down - word.dy)
                    * Mat4::from_rotation_z(word.spin + roll)
                    * Mat4::from_scale(Vec3::splat(word.scale))
            };
            let alpha = line.alpha * word.alpha;
            let mut colour = tint(word.color, (centre - left) / total.max(1.0));
            if line.bubbles.is_some() {
                colour = [1.0; 3];
            }
            drips(
                tested,
                pose(SKY_DISTANCE - 0.05, 0.0),
                -width / 2.0,
                width,
                alpha,
            );
            sky_text(
                tested,
                pose(SKY_DISTANCE + word.depth, 1.0),
                &word.text,
                font,
                [0.12; 3],
                alpha * 0.5,
            );
            sky_text(
                tested,
                pose(SKY_DISTANCE - 0.1 + word.depth, 0.0),
                &word.text,
                font,
                colour,
                alpha,
            );
        }
    }

    // Line-end flourish: sparks burst from the last word, or notes float up.
    // Each mark gets the text's own drop shadow, so it reads on a pale sky.
    if let Some((kind, p)) = line.flourish {
        let m = at(SKY_DISTANCE - 0.2);
        let behind = at(SKY_DISTANCE - 0.1) * shift(0.8, 0.8);
        let colour = line.words.last().map_or(line.color, |w| w.color);
        let fade = line.alpha * (1.0 - p * p);
        let (ox, oy) = (right + 3.0, 4.0);
        let mark = |out: &mut Vec<Vertex>, rect: [f32; 4], c: [f32; 3], alpha: f32| {
            sky_rect(out, behind, rect, [0.12; 3], alpha * 0.5);
            sky_rect(out, m, rect, c, alpha);
        };
        if kind == 1 {
            for k in 0..16u32 {
                let angle = (k as f32 + sky_hash(k) * 0.6) / 16.0 * std::f32::consts::TAU;
                let reach = 18.0 + sky_hash(k + 50) * 12.0;
                let (x, y) = (
                    ox + angle.cos() * reach * p,
                    oy + angle.sin() * reach * p + 10.0 * p * p,
                );
                let size = 2.0 * (1.0 - p) + 0.5;
                let c = mix3(colour, [1.0, 0.95, 0.8], sky_hash(k + 9) * 0.6);
                mark(tested, [x - size, y - size, x + size, y + size], c, fade);
            }
        } else {
            for k in 0..5u32 {
                // Notes leave one after another, each over its own 0.6 of the window.
                let q = ((p - k as f32 * 0.1) / 0.6).clamp(0.0, 1.0);
                if q <= 0.0 {
                    continue;
                }
                let x = ox - 8.0 + k as f32 * 8.0 + (q * 5.0 + k as f32).sin() * 2.5;
                let y = oy - 2.0 - q * (18.0 + sky_hash(k) * 10.0);
                let alpha = line.alpha * (1.0 - q * q);
                // An eighth note, half again the old size: head, stem and flag.
                mark(tested, [x - 2.4, y - 1.8, x + 1.5, y + 1.8], colour, alpha);
                mark(tested, [x + 0.6, y - 9.0, x + 1.5, y], colour, alpha);
                mark(tested, [x + 0.6, y - 9.0, x + 3.9, y - 7.5], colour, alpha);
            }
        }
    }

    // Chorus fireworks: three shells climb and burst around the line, one
    // after another, in the cover's colours with gold between.
    if let Some((p, a, b)) = line.burst {
        let m = at(SKY_DISTANCE + 0.6);
        let gold = [1.0, 0.86, 0.42];
        let shells = [
            (left + 24.0, -30.0, 0.0),
            (right - 24.0, -36.0, 0.16),
            (0.0, -52.0, 0.32),
        ];
        for (s, &(sx, sy, delay)) in shells.iter().enumerate() {
            let q = ((p - delay) / 0.66).clamp(0.0, 1.0);
            if q <= 0.0 {
                continue;
            }
            let s = s as u32;
            if q < 0.22 {
                // The rocket: a bright head climbing on a short trail.
                let r = q / 0.22;
                for j in 0..6 {
                    let y = sy + 36.0 * (1.0 - r) + j as f32 * 2.0;
                    let size = 1.1 - j as f32 * 0.15;
                    let alpha = line.alpha * (1.0 - j as f32 * 0.16);
                    sky_rect(
                        tested,
                        m,
                        [sx - size, y - size, sx + size, y + size],
                        gold,
                        alpha,
                    );
                }
                continue;
            }
            let r = (q - 0.22) / 0.78;
            let spread = 1.0 - (1.0 - r).powi(3);
            // The flash at the heart of the burst.
            if r < 0.3 {
                let g = (1.0 - r / 0.3) * 3.0;
                sky_rect(
                    tested,
                    m,
                    [sx - g, sy - g, sx + g, sy + g],
                    [1.0; 3],
                    line.alpha,
                );
            }
            for k in 0..26u32 {
                let h = sky_hash(k + s * 40);
                let angle = (k as f32 + h * 0.5) / 26.0 * std::f32::consts::TAU;
                let reach = (20.0 + h * 12.0) * spread;
                let fall = 8.0 * r * r;
                let base = [a, b, gold][(k % 3) as usize];
                let c = mix3(base, [1.0; 3], 0.25 + (1.0 - r) * 0.45);
                let alpha = line.alpha * (1.0 - r * r);
                // Each spark trails two embers back toward the centre.
                for (step, scale, dim) in [(1.0, 1.0, 1.0), (0.82, 0.65, 0.55), (0.66, 0.45, 0.3)] {
                    let (x, y) = (
                        sx + angle.cos() * reach * step,
                        sy + angle.sin() * reach * step + fall,
                    );
                    let size = (1.5 * (1.0 - r) + 0.45) * scale;
                    sky_rect(
                        tested,
                        m,
                        [x - size, y - size, x + size, y + size],
                        c,
                        alpha * dim,
                    );
                }
            }
        }
    }

    // Shooting star: the line just sung folds into a point of light that
    // streaks off across the sky.
    if line.shoot
        && let Some((previous, p)) = &line.previous
    {
        let c = mix3(line.color, [1.0; 3], 0.6);
        if *p < 0.3 {
            let a = p / 0.3;
            let squeeze =
                shift(0.0, -14.0) * Mat4::from_scale(Vec3::new(1.0 - a * 0.97, 1.0 - a * 0.6, 1.0));
            sky_text(
                tested,
                at(SKY_DISTANCE - 0.1) * squeeze,
                previous,
                font,
                mix3(line.color, [1.0; 3], a),
                line.alpha * (0.7 + 0.3 * a),
            );
        } else {
            let b = (p - 0.3) / 0.7;
            let m = at(SKY_DISTANCE - 0.1);
            let path = |u: f32| {
                let e = u.max(0.0).powf(1.6);
                [-170.0 * e, -10.0 - 60.0 * e - 25.0 * e * e]
            };
            let fade = line.alpha * (1.0 - b * b);
            for j in 0..16 {
                let [x, y] = path(b - j as f32 * 0.024);
                let size = (2.0 - j as f32 * 0.09).max(0.3);
                let alpha = fade * (1.0 - j as f32 / 16.0);
                sky_rect(
                    tested,
                    m,
                    [x - size, y - size, x + size, y + size],
                    c,
                    alpha,
                );
            }
            // A flash where it set off.
            if b < 0.25 {
                let g = 1.0 - b / 0.25;
                for k in 0..6u32 {
                    let angle = k as f32 / 6.0 * std::f32::consts::TAU;
                    let (x, y) = (
                        angle.cos() * 6.0 * (1.0 - g),
                        -14.0 + angle.sin() * 6.0 * (1.0 - g),
                    );
                    sky_rect(
                        tested,
                        m,
                        [x - 0.6, y - 0.6, x + 0.6, y + 0.6],
                        c,
                        line.alpha * g,
                    );
                }
            }
        }
    }

    // The line just sung: Echo rises and dissolves it; Clouds breaks it apart.
    if let Some((previous, risen)) = &line.previous
        && !line.shoot
    {
        let fade = line.alpha * (1.0 - risen) * 0.6;
        if line.scatter {
            let parts: Vec<&str> = previous.split_whitespace().collect();
            let pw: Vec<f32> = parts.iter().map(|w| font.width(w) as f32).collect();
            let ptotal = pw.iter().sum::<f32>() + space * pw.len().saturating_sub(1) as f32;
            let mid = (parts.len() as f32 - 1.0) / 2.0;
            let mut x = -ptotal / 2.0;
            for (i, (word, &width)) in parts.iter().zip(&pw).enumerate() {
                let centre = x + width / 2.0;
                x += width + space;
                let drift =
                    (i as f32 - mid) * 9.0 * risen + (sky_hash(i as u32) - 0.5) * 8.0 * risen;
                let rise = -14.0 - (10.0 + sky_hash(i as u32 + 7) * 10.0) * risen;
                let m = at(SKY_DISTANCE)
                    * shift(centre + drift, rise)
                    * Mat4::from_rotation_z((sky_hash(i as u32 + 3) - 0.5) * 0.8 * risen)
                    * Mat4::from_scale(Vec3::splat(0.85 + 0.2 * risen));
                sky_text(tested, m, word, font, line.color, fade);
            }
        } else {
            let up = shift(0.0, -14.0 - 22.0 * risen)
                * Mat4::from_scale(Vec3::splat(0.85 - 0.15 * risen));
            sky_text(
                tested,
                at(SKY_DISTANCE) * shift(1.0, 1.0) * up,
                previous,
                font,
                [0.12; 3],
                fade * 0.5,
            );
            sky_text(
                tested,
                at(SKY_DISTANCE - 0.1) * up,
                previous,
                font,
                line.color,
                fade,
            );
        }
    }

    if let Some((_, side, _)) = &line.bubbles {
        // The other side starts typing once this line is fully sung.
        if line.next.is_some() || line.words.iter().all(|w| w.alpha >= 1.0) {
            let right = !side;
            let cx = if right { COLUMN - 14.0 } else { -COLUMN + 14.0 };
            let m = at(SKY_DISTANCE + 0.4) * shift(cx, 17.0);
            let colour = if right {
                [0.04, 0.5, 1.0]
            } else {
                [0.24, 0.24, 0.27]
            };
            chat_bubble(tested, m, 9.0, right, colour, line.alpha * 0.8);
            for i in 0..3 {
                let x = -4.0 + i as f32 * 4.0;
                let hop = (t * 6.0 - i as f32 * 0.9).sin().max(0.0) * 1.5;
                let y = 3.75 - hop;
                sky_rect(
                    tested,
                    m * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.1 / f)),
                    [x - 1.0, y - 1.0, x + 1.0, y + 1.0],
                    [0.85; 3],
                    line.alpha * (0.6 + 0.4 * hop / 1.5),
                );
            }
        }
        return;
    }
    if let Some(next) = &line.next {
        let below_y = ring.map_or(11.0, |r| r + 8.0);
        let below = shift(0.0, below_y) * Mat4::from_scale(Vec3::splat(0.65));
        sky_text(
            tested,
            at(SKY_DISTANCE) * shift(1.0, 1.0) * below,
            next,
            font,
            [0.12; 3],
            line.alpha * 0.25,
        );
        sky_text(
            tested,
            at(SKY_DISTANCE - 0.1) * below,
            next,
            font,
            [1.0; 3],
            line.alpha * 0.5,
        );
    }
}

/// The unicode pages world labels would need for `text`.
pub fn label_pages(text: &str, pages: &mut Vec<u8>) {
    for c in text.chars() {
        if c != '§' && c != ' ' && crate::ui::ascii_index(c).is_none() && (c as u32) < 0x1_0000 {
            let page = (c as u32 >> 8) as u8;
            if !pages.contains(&page) {
                pages.push(page);
            }
        }
    }
}

/// `FontRenderer.renderStringAtPos` for world labels from `x`: colour codes
/// reset the style, bold draws twice a pixel apart, italic leans, unicode
/// glyphs come from their resident page.
fn label_line(
    out: &mut Vec<Vertex>,
    matrix: Mat4,
    text: &str,
    mut x: f32,
    font: &LabelFont<'_>,
    base: [f32; 3],
) {
    let scale = 1.0 / LAYER_SIZE as f32;
    let (mut colour, mut bold, mut italic) = (base, false, false);
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            match chars.next().map(|c| c.to_ascii_lowercase()) {
                Some(code @ ('0'..='9' | 'a'..='f')) => {
                    colour = crate::ui::color_code(code.to_digit(16).unwrap_or(15) as usize);
                    (bold, italic) = (false, false);
                }
                Some('l') => bold = true,
                Some('o') => italic = true,
                Some('r') => (colour, bold, italic) = (base, false, false),
                _ => {}
            }
            continue;
        }
        let width = font.char_width(c);
        // Corners in label pixels and texels on the 128-pixel layer.
        let quad = if c == ' ' {
            None
        } else if let Some(index) = crate::ui::ascii_index(c) {
            (width > 1).then(|| {
                let (u, v) = ((index % 16 * 8) as f32, (index / 16 * 8) as f32);
                let w = width as f32 - 1.01;
                (Texture::Font as u32, [u, v, w, 7.99], w)
            })
        } else {
            let size = font.sizes.get(c as usize).copied().unwrap_or(0);
            let page = font.layer((c as u32 >> 8) as u8);
            page.filter(|_| size != 0).map(|layer| {
                let (first, last) = (f32::from(size >> 4), f32::from((size & 15) + 1));
                let code = c as u32 & 255;
                let (u, v) = ((code % 16 * 16) as f32 + first, (code / 16 * 16) as f32);
                let span = last - first - 0.02;
                (
                    layer,
                    [u / 2.0, v / 2.0, span / 2.0, 15.98 / 2.0],
                    span / 2.0,
                )
            })
        };
        if let Some((layer, [u, v, uw, vh], w)) = quad {
            let lean = if italic { 1.0 } else { 0.0 };
            let copies: &[f32] = if bold { &[0.0, 1.0] } else { &[0.0] };
            for &shift in copies {
                let left = x + shift;
                let corners = [
                    Vec3::new(left + lean, 0.0, 0.0),
                    Vec3::new(left - lean, 7.99, 0.0),
                    Vec3::new(left + w - lean, 7.99, 0.0),
                    Vec3::new(left + w + lean, 0.0, 0.0),
                ]
                .map(|point| matrix.transform_point3(point).to_array());
                let uv = [[u, v], [u, v + vh], [u + uw, v + vh], [u + uw, v]]
                    .map(|[a, b]| [a * scale, b * scale]);
                for index in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
                    out.push(Vertex {
                        position: corners[index],
                        uv: uv[index],
                        layer,
                        color: colour,
                        hurt: 0.0,
                    });
                }
            }
        }
        x += (width + i32::from(bold && width > 0)) as f32;
    }
}

/// The label's backing: black at alpha 0.25 from (-half - 1, -1) to
/// (half + 1, 8) in label pixels, both sides.
fn label_backing(out: &mut Vec<Vertex>, matrix: Mat4, half: i32) {
    let (left, right) = ((-half - 1) as f32, (half + 1) as f32);
    let corners = [
        Vec3::new(left, -1.0, 0.0),
        Vec3::new(left, 8.0, 0.0),
        Vec3::new(right, 8.0, 0.0),
        Vec3::new(right, -1.0, 0.0),
    ]
    .map(|point| matrix.transform_point3(point).to_array());
    for index in [0, 1, 2, 0, 2, 3] {
        out.push(Vertex {
            position: corners[index],
            uv: [0.0; 2],
            layer: u32::MAX,
            color: [0.0; 3],
            hurt: 0.25,
        });
    }
}

/// `TileEntitySignRenderer`: standing signs rotate by metadata sixteenths;
/// wall signs face their metadata direction and hide the post.
pub fn sign(
    out: &mut Vec<Vertex>,
    at: Vec3,
    standing: bool,
    meta: u8,
    lines: &[String; 4],
    widths: &[u8; 256],
    light: f32,
) {
    let scale = 0.666_666_7f32;
    let mut matrix = Mat4::from_translation(at + Vec3::new(0.5, 0.75 * scale, 0.5));
    if standing {
        matrix *= Mat4::from_rotation_y((-(f32::from(meta) * 360.0) / 16.0).to_radians());
    } else {
        let rotation: f32 = match meta {
            2 => 180.0,
            4 => 90.0,
            5 => -90.0,
            _ => 0.0,
        };
        matrix *= Mat4::from_rotation_y((-rotation).to_radians())
            * Mat4::from_translation(Vec3::new(0.0, -0.3125, -0.4375));
    }
    let model = matrix * Mat4::from_scale(Vec3::new(scale, -scale, -scale));
    let tint = [light; 3];
    add(
        out,
        part(model, [0.0; 3], [0.0; 3]),
        cuboid(0.0, 0.0, [-12.0, -14.0, -1.0], [24, 12, 2]),
        Texture::Sign,
        tint,
    );
    if standing {
        add(
            out,
            part(model, [0.0; 3], [0.0; 3]),
            cuboid(0.0, 14.0, [-1.0, -2.0, -1.0], [2, 14, 2]),
            Texture::Sign,
            tint,
        );
    }
    let text_scale = 0.015_625 * scale;
    let text = matrix
        * Mat4::from_translation(Vec3::new(0.0, 0.5 * scale, 0.07 * scale))
        * Mat4::from_scale(Vec3::new(text_scale, -text_scale, text_scale));
    for (row, line) in lines.iter().enumerate() {
        let line = sign_fit(line, widths);
        styled_line(out, text, &line, row as f32 * 10.0 - 20.0, widths, [0.0; 3]);
    }
}

/// One glyph of `§`-formatted text as `FontRenderer.renderStringAtPos` draws
/// it: colour, bold (a second copy a pixel right, one pixel wider) and
/// italic (top leaned a pixel right, bottom a pixel left).
#[derive(Clone, Copy)]
struct Glyph {
    index: usize,
    colour: [f32; 3],
    bold: bool,
    italic: bool,
}

/// A colour code resets the styles; `§r` resets everything; `§k`, `§m` and
/// `§n` are read but not drawn.
fn styled_glyphs(text: &str, base: [f32; 3]) -> impl Iterator<Item = Glyph> + Clone + '_ {
    let mut style = Glyph {
        index: 0,
        colour: base,
        bold: false,
        italic: false,
    };
    let mut chars = text.chars();
    std::iter::from_fn(move || {
        while let Some(c) = chars.next() {
            if c == '§' {
                match chars.next().map(|c| c.to_ascii_lowercase()) {
                    Some(code @ ('0'..='9' | 'a'..='f')) => {
                        let index = code.to_digit(16).unwrap_or(15) as usize;
                        style.colour = crate::ui::color_code(index);
                        style.bold = false;
                        style.italic = false;
                    }
                    Some('l') => style.bold = true,
                    Some('o') => style.italic = true,
                    Some('r') => {
                        style.colour = base;
                        style.bold = false;
                        style.italic = false;
                    }
                    _ => {}
                }
                continue;
            }
            if let Some(index) = crate::ui::ascii_index(c) {
                return Some(Glyph { index, ..style });
            }
        }
        None
    })
}

/// `FontRenderer.getStringWidth` of a glyph: bold adds a pixel.
fn advance(glyph: &Glyph, widths: &[u8; 256]) -> f32 {
    f32::from(widths[glyph.index]) + if glyph.bold { 1.0 } else { 0.0 }
}

/// `TileEntitySignRenderer` shows the first line `GuiUtilRenderComponents
/// .splitText` makes at 90 pixels: cut to fit, back to the last space when
/// one falls inside.
fn sign_fit(text: &str, widths: &[u8; 256]) -> String {
    let mut width = 0.0;
    let mut cut = text.len();
    let mut chars = text.char_indices().peekable();
    let mut probe = Glyph {
        index: 0,
        colour: [0.0; 3],
        bold: false,
        italic: false,
    };
    while let Some((at, c)) = chars.next() {
        if c == '§' {
            match chars.next().map(|(_, c)| c.to_ascii_lowercase()) {
                Some('0'..='9' | 'a'..='f' | 'r') => probe.bold = false,
                Some('l') => probe.bold = true,
                _ => {}
            }
            continue;
        }
        let Some(index) = crate::ui::ascii_index(c) else {
            continue;
        };
        probe.index = index;
        width += advance(&probe, widths);
        if width > 90.0 {
            cut = at;
            break;
        }
    }
    if cut == text.len() {
        return text.to_owned();
    }
    let head = &text[..cut];
    match head.rfind(' ') {
        Some(space)
            if styled_glyphs(&head[..space], [0.0; 3]).any(|glyph| widths[glyph.index] > 0) =>
        {
            head[..space].to_owned()
        }
        _ => head.to_owned(),
    }
}

/// Sign text with bold and italic (`renderStringAtPos`).
fn styled_line(
    out: &mut Vec<Vertex>,
    matrix: Mat4,
    text: &str,
    y: f32,
    widths: &[u8; 256],
    base: [f32; 3],
) {
    let glyphs = styled_glyphs(text, base);
    let total: f32 = glyphs.clone().map(|glyph| advance(&glyph, widths)).sum();
    let mut x = (-total / 2.0).trunc();
    let scale = 1.0 / LAYER_SIZE as f32;
    for glyph in glyphs {
        let width = f32::from(widths[glyph.index]);
        if glyph.index != 32 && width > 1.0 {
            let (u, v) = ((glyph.index % 16 * 8) as f32, (glyph.index / 16 * 8) as f32);
            let w = width - 1.01;
            let lean = if glyph.italic { 1.0 } else { 0.0 };
            let copies: &[f32] = if glyph.bold { &[0.0, 1.0] } else { &[0.0] };
            for &shift in copies {
                let left = x + shift;
                let corners = [
                    Vec3::new(left + lean, y, 0.0),
                    Vec3::new(left - lean, y + 7.99, 0.0),
                    Vec3::new(left + w - lean, y + 7.99, 0.0),
                    Vec3::new(left + w + lean, y, 0.0),
                ]
                .map(|point| matrix.transform_point3(point).to_array());
                let uv = [[u, v], [u, v + 7.99], [u + w, v + 7.99], [u + w, v]]
                    .map(|[a, b]| [a * scale, b * scale]);
                // Text faces the sign front; draw both windings so either side is visible.
                for index in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
                    out.push(Vertex {
                        position: corners[index],
                        uv: uv[index],
                        layer: Texture::Font as u32,
                        color: glyph.colour,
                        hurt: 0.0,
                    });
                }
            }
        }
        x += advance(&glyph, widths);
    }
}

/// An owned player head to draw this frame (`terrain::heads`).
#[derive(Clone)]
pub struct Head {
    pub at: Vec3,
    pub facing: u8,
    pub rotation: u8,
    pub uuid: u128,
    pub profile: std::sync::Arc<horizon_protocol_47::player_list::Profile>,
    pub light: f32,
}

/// A player head in the skin at texture layer `skin`, with its hat layer.
pub fn player_head(out: &mut Vec<Vertex>, head: &Head, skin: u32) {
    skull_model(
        out,
        head.at,
        head.facing,
        head.rotation,
        skin,
        true,
        head.light,
    );
}

/// `TileEntitySkullRenderer` with `ModelSkeletonHead` (or the player head).
pub fn skull(out: &mut Vec<Vertex>, at: Vec3, facing: u8, kind: u8, rotation: u8, light: f32) {
    let texture = skull_texture(kind);
    skull_model(out, at, facing, rotation, texture as u32, kind == 3, light);
}

/// Vanilla's five skull material choices (TileEntitySkullRenderer).
pub(crate) fn skull_texture(kind: u8) -> Texture {
    match kind {
        1 => Texture::WitherSkeleton,
        2 => Texture::Zombie,
        3 => Texture::Steve,
        4 => Texture::Creeper,
        _ => Texture::Skeleton,
    }
}
/// RenderItem.renderItem and TileEntityItemStackRenderer.renderByItem's
/// builtin skull chain, after the item's camera transform, in block units.
pub(crate) fn item_skull(out: &mut Vec<Vertex>, m: Mat4, kind: u8, layer: u32) {
    let pixel = m
        * Mat4::from_rotation_y(PI)
        * Mat4::from_translation(Vec3::new(0.0, -0.25, 0.0))
        * Mat4::from_scale(Vec3::new(-1.0 / 16.0, -1.0 / 16.0, 1.0 / 16.0));
    add(
        out,
        pixel,
        cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
        layer,
        [1.0; 3],
    );
    if kind == 3 {
        add(
            out,
            pixel,
            cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.25),
            layer,
            [1.0; 3],
        );
    }
}

fn skull_model(
    out: &mut Vec<Vertex>,
    at: Vec3,
    facing: u8,
    rotation: u8,
    texture: u32,
    hat: bool,
    light: f32,
) {
    let (offset, yaw) = match facing {
        2 => (Vec3::new(0.5, 0.25, 0.74), 0.0),
        3 => (Vec3::new(0.5, 0.25, 0.26), 180.0),
        4 => (Vec3::new(0.74, 0.25, 0.5), 270.0),
        5 => (Vec3::new(0.26, 0.25, 0.5), 90.0),
        _ => (Vec3::new(0.5, 0.0, 0.5), f32::from(rotation) * 360.0 / 16.0),
    };
    let matrix = Mat4::from_translation(at + offset) * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0));
    let head = part(matrix, [0.0; 3], [0.0, yaw.to_radians(), 0.0]);
    add(
        out,
        head,
        cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
        texture,
        [light; 3],
    );
    if hat {
        add(
            out,
            head,
            cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.25),
            texture,
            [light; 3],
        );
    }
}

/// `EnumDyeColor` map colours by dye damage (Base: 0 black … 15 white).
fn dye(base: u8) -> [f32; 3] {
    const COLOURS: [u32; 16] = [
        0x191919, 0x993333, 0x667F33, 0x664C33, 0x334CB2, 0x7F3FB2, 0x4C7F99, 0x999999, 0x4C4C4C,
        0xF27FA5, 0x7FCC19, 0xE5E533, 0x6699D8, 0xB24CD8, 0xD87F33, 0xFFFFFF,
    ];
    let c = COLOURS[usize::from(base & 15)];
    [
        ((c >> 16) & 255) as f32 / 255.0,
        ((c >> 8) & 255) as f32 / 255.0,
        (c & 255) as f32 / 255.0,
    ]
}

/// A banner with patterns to draw this frame (`terrain::banners`); `layers`
/// starts with the base pattern in the base colour.
#[derive(Clone)]
pub struct PatternedBanner {
    pub at: Vec3,
    pub standing: bool,
    pub meta: u8,
    pub layers: Vec<(u8, u8)>,
    pub light: f32,
}

/// `LayeredColorMaskTexture.loadTexture` (bmc): over `banner_base`, each
/// layer's mask where its alpha is set takes alpha from the mask's red and
/// colour from `banner_base` times the dye's map colour, then draws source
/// over. `base` and every mask are 64x64 RGBA.
pub fn banner_composite(base: &[u8], masks: &[Vec<u8>], layers: &[(u8, u8)]) -> Vec<u8> {
    let mut out = base.to_vec();
    for &(pattern, colour) in layers.iter().take(17) {
        let Some(mask) = masks.get(usize::from(pattern)) else {
            continue;
        };
        if mask.len() != out.len() {
            continue;
        }
        let tint = dye(colour).map(|channel| (channel * 255.0).round() as u32);
        for ((dst, src), under) in out
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(mask.as_chunks::<4>().0)
            .zip(base.as_chunks::<4>().0)
        {
            if src[3] == 0 {
                continue;
            }
            // MathHelper.multiplyColor, then the mask's red as alpha.
            let colour: [u32; 3] = std::array::from_fn(|i| u32::from(under[i]) * tint[i] / 255);
            let alpha = f32::from(src[0]) / 255.0;
            let below = f32::from(dst[3]) / 255.0;
            let total = alpha + below * (1.0 - alpha);
            if total <= 0.0 {
                continue;
            }
            for i in 0..3 {
                let value =
                    (colour[i] as f32 * alpha + f32::from(dst[i]) * below * (1.0 - alpha)) / total;
                dst[i] = value.round().clamp(0.0, 255.0) as u8;
            }
            dst[3] = (total * 255.0).round() as u8;
        }
    }
    out
}

/// A patterned banner in the composite at texture layer `layer`.
pub fn patterned_banner(out: &mut Vec<Vertex>, banner: &PatternedBanner, layer: u32) {
    let light = [banner.light; 3];
    banner_model(
        out,
        banner.at,
        banner.standing,
        banner.meta,
        layer,
        light,
        light,
    );
}

/// `TileEntityBannerRenderer` with `ModelBanner`; the cloth takes the base dye.
pub fn banner(out: &mut Vec<Vertex>, at: Vec3, standing: bool, meta: u8, base: u8, light: f32) {
    let wood = [light; 3];
    let cloth = dye(base).map(|channel| channel * light);
    banner_model(out, at, standing, meta, Texture::Banner as u32, cloth, wood);
}

fn banner_model(
    out: &mut Vec<Vertex>,
    at: Vec3,
    standing: bool,
    meta: u8,
    texture: u32,
    cloth: [f32; 3],
    wood: [f32; 3],
) {
    let scale = 0.666_666_7f32;
    let mut matrix = Mat4::from_translation(at + Vec3::new(0.5, 0.75 * scale, 0.5));
    if standing {
        matrix *= Mat4::from_rotation_y((-(f32::from(meta) * 360.0) / 16.0).to_radians());
    } else {
        let rotation: f32 = match meta {
            2 => 180.0,
            4 => 90.0,
            5 => -90.0,
            _ => 0.0,
        };
        matrix *= Mat4::from_rotation_y((-rotation).to_radians())
            * Mat4::from_translation(Vec3::new(0.0, -0.3125, -0.4375));
    }
    let model = matrix * Mat4::from_scale(Vec3::new(scale, -scale, -scale));
    add(
        out,
        part(model, [0.0, -32.0, 0.0], [-0.0125 * PI, 0.0, 0.0]),
        cuboid(0.0, 0.0, [-10.0, 0.0, -2.0], [20, 40, 1]),
        texture,
        cloth,
    );
    if standing {
        add(
            out,
            part(model, [0.0; 3], [0.0; 3]),
            cuboid(44.0, 0.0, [-1.0, -30.0, -1.0], [2, 42, 2]),
            texture,
            wood,
        );
    }
    add(
        out,
        part(model, [0.0; 3], [0.0; 3]),
        cuboid(0.0, 42.0, [-10.0, -32.0, -1.0], [20, 2, 2]),
        texture,
        wood,
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn players_blink_briefly_on_their_own_rhythm_and_wince_when_hurt() {
        let shut = |uuid: u128| {
            (0..10_000u64)
                .filter(|ms| super::eyes_shut(uuid, ms * 10, false))
                .count()
        };
        // Over 100 seconds: about 20 to 30 blinks of an eighth of a second.
        let a = shut(1);
        assert!((250..=450).contains(&a), "{a}");
        let in_step = (0..10_000u64)
            .filter(|ms| {
                super::eyes_shut(1, ms * 10, false) && super::eyes_shut(0xABCDEF, ms * 10, false)
            })
            .count();
        assert!(
            in_step < a / 2,
            "two players blink together {in_step} of {a}"
        );
        assert!(super::eyes_shut(7, 1, true));
    }

    use super::*;

    #[test]
    #[ignore = "Requires HORIZON_189_TEST_JAR pointing at an owned 1.8.9 jar"]
    fn owned_firework_rocket_is_a_camera_facing_item() -> Result<(), Box<dyn std::error::Error>> {
        use horizon_protocol_47::entities::EntityPacket;
        let path = std::env::var_os("HORIZON_189_TEST_JAR").ok_or("Set HORIZON_189_TEST_JAR")?;
        let registry = crate::terrain::Registry::open(std::path::Path::new(&path))?;
        let item = horizon_protocol_47::nbt::Item {
            id: 401,
            count: 1,
            damage: 0,
            nbt: None,
        };
        let layer = registry
            .item_layer(&item)
            .ok_or("Missing fireworks sprite")?;
        let mut entities = horizon_world_189::entities::Entities::default();
        entities.apply(EntityPacket::SpawnObject {
            id: 1,
            kind: 76,
            position: [0; 3],
            pitch: 0,
            yaw: 0,
            data: 0,
            velocity: None,
        });
        let entity = entities.get(1).ok_or("Missing rocket")?;
        for (yaw, pitch) in [(0.0f32, 0.0f32), (63.0, -32.0), (-145.0, 70.0)] {
            let camera = horizon_protocol_47::play::PositionLook {
                yaw,
                pitch,
                ..Default::default()
            };
            let mut vertices = Vec::new();
            billboard_object(&mut vertices, entity, 0.0, [0; 3], &registry, camera);
            assert_eq!(vertices.len(), 12);
            let inverse = (Mat4::from_rotation_y((-yaw).to_radians())
                * Mat4::from_rotation_x(pitch.to_radians()))
            .inverse();
            for vertex in vertices {
                assert_eq!(vertex.layer, layer);
                let p = inverse.transform_point3(Vec3::from_array(vertex.position));
                assert!((p.x.abs() - 0.25).abs() < 1e-6);
                assert!((p.y.abs() - 0.25).abs() < 1e-6);
                assert!(p.z.abs() < 1e-6);
            }
        }
        Ok(())
    }

    #[test]
    fn tnt_timer_counts_down_the_learned_fuse() {
        assert_eq!(tnt_label(80, 0, 0.0), "\u{a7}a4.0s");
        assert_eq!(tnt_label(80, 50, 0.5), "\u{a7}e1.5s");
        assert_eq!(tnt_label(52, 40, 0.0), "\u{a7}c0.6s");
        // Past the fuse it holds at zero rather than counting up.
        assert_eq!(tnt_label(52, 60, 0.0), "\u{a7}c0.0s");
    }

    #[test]
    fn the_tnt_timer_label_clears_the_swollen_block() {
        // RenderTNTPrimed scales the block up to 1.3 times about its centre,
        // half a block up; the label's backing reaches 9 font pixels down
        // at the nametag scale.
        let swollen_top = 0.5 + 0.5 * 1.3;
        let label_bottom = TNT_LABEL - 9.0 * 0.016_666_668 * 1.6;
        assert!(
            label_bottom > swollen_top,
            "{label_bottom} <= {swollen_top}"
        );
    }

    #[test]
    fn glint_color_defaults_to_vanillas_purple() {
        assert_eq!(
            channels(0x8040CC),
            [128.0 / 255.0, 64.0 / 255.0, 204.0 / 255.0]
        );
        assert_eq!(
            channels(crate::settings::GLINT_COLORS[0].1),
            channels(0x8040CC)
        );
        // Armour's 0.76 of (0.5, 0.25, 0.8) is the same colour to a byte.
        for (c, v) in channels(0x8040CC).iter().zip([0.5f32, 0.25, 0.8]) {
            assert!((c - v).abs() < 0.5 / 255.0 + 1e-6);
        }
        // Packed colours survive the trip through an f32 vertex channel.
        for (_, rgb) in crate::settings::GLINT_COLORS {
            assert_eq!(rgb as f32 as u32, rgb);
        }
    }

    #[test]
    fn world_labels_draw_bold_and_unicode_hearts() {
        let mut widths = [6u8; 256];
        widths[32] = 4;
        let mut sizes = vec![0u8; 1 << 16];
        // U+2764 HEAVY BLACK HEART: columns 1 to 14 of its cell.
        sizes[0x2764] = 0x1e;
        let resident = [(0x27u8, 300u32)];
        let font = LabelFont {
            widths: &widths,
            sizes: &sizes,
            pages: &resident,
        };
        // A unicode glyph past column 7 counts the whole cell: 16 / 2 + 1.
        assert_eq!(font.char_width('\u{2764}'), 9);
        assert_eq!(font.width("20 \u{2764}"), 6 + 6 + 4 + 9);
        // getStringWidth: a colour code does not end bold, §r does.
        assert_eq!(font.width("§la§cb"), 14);
        assert_eq!(font.width("§la§rb"), 13);
        let quads = |font: &LabelFont<'_>, text: &str| {
            let mut out = Vec::new();
            label_line(&mut out, Mat4::IDENTITY, text, 0.0, font, [1.0; 3]);
            out
        };
        let heart = quads(&font, "\u{2764}");
        assert_eq!(heart.len(), 12);
        assert!(heart.iter().all(|v| v.layer == 300));
        // Its texels: column 1 of cell (4, 6) on the half-size page.
        let scale = 1.0 / LAYER_SIZE as f32;
        assert_eq!(
            heart[0].uv,
            [(4.0 * 16.0 + 1.0) / 2.0 * scale, 6.0 * 16.0 / 2.0 * scale]
        );
        assert_eq!(quads(&font, "§l\u{2764}").len(), 24, "bold draws twice");
        assert_eq!(quads(&font, "§lab").len(), 4 * 12);
        assert_eq!(quads(&font, "§la§cb").len(), 3 * 12, "a colour ends bold");
        let unloaded = LabelFont { pages: &[], ..font };
        assert!(quads(&unloaded, "\u{2764}").is_empty());
        let mut pages = Vec::new();
        label_pages("§c20 \u{2764} \u{272b}", &mut pages);
        assert_eq!(pages, [0x27]);
    }

    #[test]
    fn banner_layers_tint_the_base_and_blend_by_the_mask_red() {
        // One-pixel-wide checks on a 64x64 image: grey base, opaque.
        let base = [200u8, 100, 50, 255].repeat(64 * 64);
        let mask = |red: u8, alpha: u8| [red, 0, 0, alpha].repeat(64 * 64);
        // Red dye 0x993333 over the base where the mask is fully red.
        let out = banner_composite(&base, &[mask(255, 255)], &[(0, 1)]);
        assert_eq!(
            &out[..4],
            &[
                (200 * 0x99 / 255) as u8,
                (100 * 0x33 / 255) as u8,
                (50 * 0x33 / 255) as u8,
                255
            ]
        );
        // Mask alpha 0 leaves the base; a half-red mask blends halfway.
        assert_eq!(banner_composite(&base, &[mask(255, 0)], &[(0, 1)]), base);
        let half = banner_composite(&base, &[mask(128, 255)], &[(0, 15)]);
        assert_eq!(&half[..4], &[200, 100, 50, 255], "white dye over itself");
        let half = banner_composite(&base, &[mask(128, 255)], &[(0, 0)]);
        let black = [200u32 * 0x19 / 255, 100 * 0x19 / 255, 50 * 0x19 / 255];
        for i in 0..3 {
            let expected = (f32::from(black[i] as u8) * 128.0 / 255.0
                + f32::from(base[i]) * (1.0 - 128.0 / 255.0))
                .round() as u8;
            assert_eq!(half[i], expected);
        }
        // Unknown pattern indices and wrong-sized masks are skipped.
        assert_eq!(
            banner_composite(&base, &[vec![255; 4]], &[(0, 1), (5, 1)]),
            base
        );
    }

    #[test]
    fn sign_text_fits_ninety_pixels_with_bold_and_italic() {
        let widths = [6u8; 256];
        // Fifteen 6-pixel glyphs fill 90 pixels; the sixteenth is cut.
        assert_eq!(sign_fit(&"a".repeat(16), &widths), "a".repeat(15));
        assert_eq!(sign_fit(&"a".repeat(15), &widths), "a".repeat(15));
        // Bold glyphs are 7 pixels wide: twelve fit; back to the space.
        assert_eq!(sign_fit("§laaaaa aaaaaaaaa", &widths), "§laaaaa");
        assert_eq!(
            sign_fit("§cbbbbbbbbbbbbbbbbb", &widths),
            "§cbbbbbbbbbbbbbbb"
        );
        let quads = |text: &str| {
            let mut out = Vec::new();
            styled_line(&mut out, Mat4::IDENTITY, text, 0.0, &widths, [0.0; 3]);
            out
        };
        assert_eq!(quads("ab").len(), 2 * 12);
        assert_eq!(quads("§lab").len(), 4 * 12, "bold draws each glyph twice");
        let red = quads("§cab");
        assert!(red.iter().all(|v| v.color == crate::ui::color_code(12)));
        // §r after a colour returns to black.
        assert!(quads("§cA§rB")[12..].iter().all(|v| v.color == [0.0; 3]));
        // Italic leans the top right and the bottom left.
        let italic = quads("§oa");
        let plain = quads("a");
        assert_eq!(italic[0].position[0], plain[0].position[0] + 1.0);
        assert_eq!(italic[1].position[0], plain[1].position[0] - 1.0);
        // A colour code ends bold.
        assert_eq!(quads("§la§cb").len(), 3 * 12);
    }

    /// `add` as it was before it transformed each box corner once.
    fn add_reference(
        out: &mut Vec<Vertex>,
        matrix: Mat4,
        cube: Cuboid,
        layer: u32,
        tint: [f32; 3],
    ) {
        let [dx, dy, dz] = cube.size.map(f32::from);
        let [mut x, mut y, mut z] = cube.origin;
        let (mut x2, mut y2, mut z2) = (x + dx, y + dy, z + dz);
        x -= cube.inflate;
        y -= cube.inflate;
        z -= cube.inflate;
        x2 += cube.inflate;
        y2 += cube.inflate;
        z2 += cube.inflate;
        if cube.mirror {
            std::mem::swap(&mut x, &mut x2);
        }
        let v7 = [x, y, z];
        let v0 = [x2, y, z];
        let v1 = [x2, y2, z];
        let v2 = [x, y2, z];
        let v3 = [x, y, z2];
        let v4 = [x2, y, z2];
        let v5 = [x2, y2, z2];
        let v6 = [x, y2, z2];
        let (u, v) = (cube.u, cube.v);
        let quads = [
            (
                [v4, v0, v1, v5],
                u + dz + dx,
                v + dz,
                u + dz + dx + dz,
                v + dz + dy,
            ),
            ([v7, v3, v6, v2], u, v + dz, u + dz, v + dz + dy),
            ([v4, v3, v7, v0], u + dz, v, u + dz + dx, v + dz),
            ([v1, v2, v6, v5], u + dz + dx, v + dz, u + dz + dx + dx, v),
            ([v0, v7, v2, v1], u + dz, v + dz, u + dz + dx, v + dz + dy),
            (
                [v3, v4, v5, v6],
                u + dz + dx + dz,
                v + dz,
                u + dz + dx + dz + dx,
                v + dz + dy,
            ),
        ];
        let centre =
            matrix.transform_point3(Vec3::new((x + x2) / 2.0, (y + y2) / 2.0, (z + z2) / 2.0));
        let scale = 1.0 / LAYER_SIZE as f32;
        for (corners, u1, v1, u2, v2) in quads {
            let uv = [[u2, v1], [u1, v1], [u1, v2], [u2, v2]].map(|[a, b]| [a * scale, b * scale]);
            let points = corners.map(|corner| matrix.transform_point3(Vec3::from(corner)));
            let normal = (points[1] - points[0]).cross(points[2] - points[0]);
            if normal.length_squared() == 0.0 {
                continue;
            }
            let normal = normal.normalize();
            let middle = (points[0] + points[2]) * 0.5;
            let outward = normal.dot(middle - centre) >= 0.0;
            let order = if outward {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            let facing = if outward { normal } else { -normal };
            let light = shade(facing);
            for index in order {
                out.push(Vertex {
                    position: points[index].to_array(),
                    uv: uv[index],
                    layer,
                    color: tint.map(|channel| channel * light),
                    hurt: 0.0,
                });
            }
        }
    }

    #[test]
    fn box_cache_keys_all_geometry_inputs_and_stays_bounded() {
        let base = cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]);
        let mut variants = vec![base];
        let mut changed = base;
        changed.u = 32.0;
        variants.push(changed);
        changed = base;
        changed.v = 16.0;
        variants.push(changed);
        for axis in 0..3 {
            changed = base;
            changed.origin[axis] += 1.0;
            variants.push(changed);
            changed = base;
            changed.size[axis] += 1;
            variants.push(changed);
        }
        variants.push(base.inflated(0.5));
        changed = base;
        changed.mirror = true;
        variants.push(changed);
        let mut cache = BoxCache::default();
        for (index, cube) in variants.iter().copied().enumerate() {
            let mut actual = Vec::new();
            let mut expected = Vec::new();
            let matrix = Mat4::from_rotation_y(index as f32 * 0.3);
            let layer = 100 + index as u32;
            let tint = [0.25, 0.5, 0.75];
            cache
                .get(cube)
                .unwrap()
                .emit(&mut actual, matrix, layer, tint);
            add_reference(&mut expected, matrix, cube, layer, tint);
            assert_eq!(
                bytemuck::cast_slice::<Vertex, u8>(&actual),
                bytemuck::cast_slice::<Vertex, u8>(&expected)
            );
        }
        assert_eq!(cache.geometry.len(), variants.len());
        for index in 0..BOX_CACHE_LIMIT {
            let _ = cache.get(cuboid(index as f32 + 100.0, 0.0, [0.0; 3], [1, 1, 1]));
        }
        assert_eq!(cache.geometry.len(), BOX_CACHE_LIMIT);
        let uncommon = cuboid(-100.0, 0.0, [0.0; 3], [3, 7, 1]);
        assert!(cache.get(uncommon).is_none());
        // A miss at capacity still draws; existing entries remain reusable
        // under a new pose, texture and tint (including another player's skin).
        for cube in [uncommon, base] {
            let mut actual = Vec::new();
            let mut expected = Vec::new();
            let matrix = Mat4::from_translation(Vec3::new(9.0, 3.0, -1.0))
                * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
            let fallback;
            let geometry = match cache.get(cube) {
                Some(geometry) => geometry,
                None => {
                    fallback = BoxGeometry::new(cube);
                    &fallback
                }
            };
            geometry.emit(&mut actual, matrix, 500, [0.9; 3]);
            add_reference(&mut expected, matrix, cube, 500, [0.9; 3]);
            assert_eq!(
                bytemuck::cast_slice::<Vertex, u8>(&actual),
                bytemuck::cast_slice::<Vertex, u8>(&expected)
            );
        }
        assert!(cache.get(base).is_some());
        assert_eq!(cache.geometry.len(), BOX_CACHE_LIMIT);
    }

    #[test]
    fn boxes_transform_each_corner_once_and_emit_the_same_vertices_bit_for_bit() {
        let mut cubes = vec![
            cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
            cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.5),
            cuboid(16.0, 16.0, [-4.0, 0.0, -2.0], [8, 12, 4]).inflated(0.25),
            cuboid(40.0, 16.0, [-3.0, -2.0, -2.0], [3, 12, 4]),
            // Flat and empty boxes skip their zero-area faces.
            cuboid(0.0, 0.0, [-5.0, 0.0, 0.0], [10, 16, 0]),
            cuboid(0.0, 0.0, [0.0; 3], [0, 0, 0]),
        ];
        let mut mirrored = cuboid(40.0, 16.0, [-1.0, -2.0, -2.0], [4, 12, 4]).inflated(1.0);
        mirrored.mirror = true;
        cubes.push(mirrored);
        let matrices = [
            Mat4::IDENTITY,
            part(
                Mat4::from_translation(Vec3::new(12.3, 64.0, -7.9))
                    * Mat4::from_rotation_y(2.1)
                    * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0))
                    * Mat4::from_scale(Vec3::splat(0.9375)),
                [-5.0, 2.0, 0.0],
                [-0.7, 0.3, 0.1],
            ),
            Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0)),
            Mat4::from_scale(Vec3::new(0.0, 1.0, 1.0)),
            Mat4::from_rotation_x(1.0) * Mat4::from_scale(Vec3::new(1.0, 1.0, -2.0)),
        ];
        for (c, cube) in cubes.into_iter().enumerate() {
            for (m, matrix) in matrices.into_iter().enumerate() {
                let mut fast = vec![<Vertex as bytemuck::Zeroable>::zeroed()];
                let mut reference = fast.clone();
                add(&mut fast, matrix, cube, 42u32, [0.9, 0.5, 0.25]);
                add_reference(&mut reference, matrix, cube, 42, [0.9, 0.5, 0.25]);
                assert_eq!(fast.len(), reference.len(), "cube {c} matrix {m}");
                assert_eq!(
                    bytemuck::cast_slice::<Vertex, u8>(&fast),
                    bytemuck::cast_slice::<Vertex, u8>(&reference),
                    "cube {c} matrix {m}"
                );
            }
        }
    }

    #[test]
    fn a_bent_limb_keeps_its_upper_half_and_turns_its_lower_half() {
        let bend = Bend {
            angle: std::f32::consts::FRAC_PI_2,
            axis: 0.0,
            pivot: Vec3::new(0.0, 4.0, 0.0),
        };
        let shoulder = Vec3::new(1.0, -2.0, 1.0);
        assert_eq!(bend.apply(shoulder), shoulder);
        // The hand end turns a quarter about +X round the elbow.
        let hand = bend.apply(Vec3::new(0.0, 10.0, 0.0));
        assert!((hand - Vec3::new(0.0, 4.0, 6.0)).length() < 1e-4, "{hand}");
        // The crease turns half as far, along the axis unchanged.
        let crease = bend.apply(Vec3::new(2.0, 4.0, 0.0));
        assert!(
            (crease - Vec3::new(2.0, 4.0, 0.0)).length() < 1e-4,
            "{crease}"
        );
        // The outside of the bend (the front, as the hand turns back)
        // stretches down to meet both halves: widened by 1 / cos(45°).
        let front = bend.apply(Vec3::new(0.0, 4.0, -2.0));
        assert!(
            (front - Vec3::new(0.0, 6.0, -2.0)).length() < 1e-4,
            "{front}"
        );
        // A bent box still emits every face, split sides included.
        let mut out = Vec::new();
        add_bent(
            &mut out,
            Mat4::IDENTITY,
            cuboid(40.0, 16.0, [-3.0, -2.0, -2.0], [4, 12, 4]),
            0u32,
            [1.0; 3],
            &bend,
        );
        assert_eq!(out.len(), (2 + 4 * 2) * 6);
    }

    #[test]
    fn the_inventory_model_stands_at_the_box_thirty_pixels_a_block() {
        let screen = (480.0, 300.0);
        let at = (142.0, 142.0);
        let m = inventory_model_matrix(at, 0.0, screen);
        let to_gui = |p: Vec3| {
            let c = m.project_point3(p);
            (
                (c.x + 1.0) / 2.0 * screen.0,
                (1.0 - c.y) / 2.0 * screen.1,
                c.z,
            )
        };
        let (fx, fy, fz) = to_gui(Vec3::ZERO);
        assert!((fx - 142.0).abs() < 1e-3 && (fy - 142.0).abs() < 1e-3);
        // A player's head top (1.8 blocks) is 54 interface pixels higher.
        let (hx, hy, _) = to_gui(Vec3::new(0.0, 1.8, 0.0));
        assert!((hx - 142.0).abs() < 1e-3 && (hy - 88.0).abs() < 1e-3);
        // The half turn and the -30 scale cancel on x: model +x is drawn to
        // the right, and the side facing the viewer is nearer.
        let (rx, _, _) = to_gui(Vec3::X);
        assert!((rx - 172.0).abs() < 1e-3, "{rx}");
        let (_, _, near) = to_gui(Vec3::Z);
        assert!(near > fz && (0.0..=1.0).contains(&near));
    }

    #[test]
    fn glint_follows_has_effect() {
        use horizon_protocol_47::nbt::{Item, Tag};
        let item = |id, damage, nbt| Item {
            id,
            count: 1,
            damage,
            nbt,
        };
        let enchanted = Some(Tag::Compound(vec![(
            "ench".into(),
            Tag::List(vec![Tag::Compound(vec![])]),
        )]));
        assert!(has_glint(&item(276, 0, enchanted)));
        assert!(!has_glint(&item(276, 0, None)));
        assert!(has_glint(&item(322, 1, None)));
        assert!(!has_glint(&item(322, 0, None)));
        assert!(has_glint(&item(373, 8201, None)));
        assert!(!has_glint(&item(373, 16, None)));
        assert!(has_glint(&item(384, 0, None)));
    }

    #[test]
    fn java_random_matches_the_seed_187_sequence() {
        let mut random = JavaRandom::new(187);
        assert_eq!(random.next_float().to_bits(), 1_060_997_411);
        assert!((random.next_float() - 0.583_058_1).abs() < 1e-6);
        assert_eq!(random.next_float().to_bits(), 1_054_896_808);
    }

    #[test]
    fn skin_and_cape_bindings_follow_player_parts_metadata() {
        use horizon_protocol_47::{entities::EntityPacket, nbt::Meta};
        use horizon_world_189::entities::Entities;
        let mut tracked = Entities::default();
        tracked.apply(EntityPacket::SpawnPlayer {
            id: 1,
            uuid: 7,
            position: [0; 3],
            yaw: 0,
            pitch: 0,
            held_item: 0,
            metadata: vec![],
        });
        let bindings = crate::skins::Bindings::from_iter([(
            7,
            crate::skins::Binding {
                skin: 1000,
                cape: Some(1001),
                slim: true,
            },
        )]);
        let mut out = Vec::new();
        entities(
            &mut out,
            &[(1, tracked.get(1).unwrap().clone())],
            0.5,
            [0; 3],
            None,
            Some(&bindings),
            Default::default(),
            &mut Vec::new(),
            0,
            None,
            &|_| true,
        );
        assert!(out.iter().any(|v| v.layer == 1000));
        assert!(out.iter().any(|v| v.layer == 1001));
        tracked.apply(EntityPacket::Metadata {
            id: 1,
            entries: vec![(10, Meta::Byte(0x7e))],
        });
        out.clear();
        entities(
            &mut out,
            &[(1, tracked.get(1).unwrap().clone())],
            0.5,
            [0; 3],
            None,
            Some(&bindings),
            Default::default(),
            &mut Vec::new(),
            0,
            None,
            &|_| true,
        );
        assert!(out.iter().any(|v| v.layer == 1000));
        assert!(out.iter().all(|v| v.layer != 1001));
    }

    #[test]
    fn common_mob_meshes_use_owned_layers_and_shearing_removes_fleece() {
        use horizon_protocol_47::{entities::EntityPacket, nbt::Meta};
        use horizon_world_189::entities::Entities;
        for (kind, texture) in [
            (52, Texture::Spider),
            (59, Texture::CaveSpider),
            (55, Texture::Slime),
            (58, Texture::Enderman),
            (91, Texture::Sheep),
            (93, Texture::Chicken),
            (95, Texture::Wolf),
        ] {
            let mut tracked = Entities::default();
            tracked.apply(EntityPacket::SpawnMob {
                id: 1,
                kind,
                position: [0; 3],
                yaw: 0,
                pitch: 0,
                head_yaw: 0,
                metadata: vec![],
            });
            let mut out = Vec::new();
            entities(
                &mut out,
                &[(1, tracked.get(1).unwrap().clone())],
                0.5,
                [0; 3],
                None,
                None,
                Default::default(),
                &mut Vec::new(),
                0,
                None,
                &|_| true,
            );
            assert!(out.iter().any(|v| v.layer == texture as u32));
            assert!(out.iter().flat_map(|v| v.position).all(f32::is_finite));
            if kind == 91 {
                assert!(out.iter().any(|v| v.layer == Texture::Wool as u32));
                tracked.apply(EntityPacket::Metadata {
                    id: 1,
                    entries: vec![(16, Meta::Byte(16))],
                });
                out.clear();
                entities(
                    &mut out,
                    &[(1, tracked.get(1).unwrap().clone())],
                    0.5,
                    [0; 3],
                    None,
                    None,
                    Default::default(),
                    &mut Vec::new(),
                    0,
                    None,
                    &|_| true,
                );
                assert!(out.iter().all(|v| v.layer != Texture::Wool as u32));
            }
        }
    }

    #[test]
    fn equipment_meshes_follow_slots_and_hidden_players_emit_nothing() {
        use horizon_protocol_47::{
            entities::EntityPacket,
            nbt::{Item, Meta},
        };
        use horizon_world_189::entities::Entities;
        let mut tracked = Entities::default();
        tracked.apply(EntityPacket::SpawnPlayer {
            id: 1,
            uuid: 0,
            position: [0; 3],
            yaw: 0,
            pitch: 0,
            held_item: 0,
            metadata: vec![],
        });
        for (slot, id) in [(0, 276), (1, 313), (2, 312), (3, 311), (4, 310)] {
            tracked.apply(EntityPacket::Equipment {
                id: 1,
                slot,
                item: Some(Item {
                    id,
                    count: 1,
                    damage: 0,
                    nbt: None,
                }),
            });
        }
        let entities = vec![(1, tracked.get(1).unwrap().clone())];
        let mut vertices = Vec::new();
        super::entities(
            &mut vertices,
            &entities,
            0.5,
            [0; 3],
            None,
            None,
            Default::default(),
            &mut Vec::new(),
            0,
            None,
            &|_| true,
        );
        for layer in [Texture::Diamond1, Texture::Diamond2, Texture::DiamondSword] {
            assert!(vertices.iter().any(|v| v.layer == layer as u32));
        }
        assert!(vertices.iter().flat_map(|v| v.position).all(f32::is_finite));
        tracked.apply(EntityPacket::Metadata {
            id: 1,
            entries: vec![(0, Meta::Byte(0x20))],
        });
        vertices.clear();
        super::entities(
            &mut vertices,
            &[(1, tracked.get(1).unwrap().clone())],
            0.5,
            [0; 3],
            None,
            None,
            Default::default(),
            &mut Vec::new(),
            0,
            None,
            &|_| true,
        );
        assert!(vertices.is_empty());
    }

    #[test]
    fn boxes_emit_six_outward_faces_with_layer_scaled_uvs() {
        let mut out = Vec::new();
        add(
            &mut out,
            Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0)),
            cuboid(0.0, 0.0, [0.0; 3], [8, 8, 8]),
            Texture::Steve,
            [1.0; 3],
        );
        assert_eq!(out.len(), 36);
        // Every triangle winds counter-clockwise from outside despite the
        // mirroring scale.
        for triangle in out.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(triangle[i].position));
            let normal = (b - a).cross(c - a);
            let centre = (a + b + c) / 3.0 - Vec3::new(-4.0, -4.0, 4.0);
            assert!(normal.dot(centre) > 0.0);
        }
        assert!(
            out.iter()
                .all(|v| v.uv[0] <= 32.0 / 128.0 && v.uv[1] <= 16.0 / 128.0)
        );
        let mut font = vec![0u8; 128 * 128 * 4];
        // Glyph 'A' (65) cell at (8, 32): opaque columns 0..=4.
        for x in 0..5 {
            font[((32 + 3) * 128 + 8 + x) * 4 + 3] = 255;
        }
        let widths = glyph_widths(&font, 128);
        assert_eq!((widths[65], widths[32]), (6, 4));
    }
}
