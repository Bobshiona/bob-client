//! The launcher's live scene: your skin, holding a diamond sword, on a
//! small floating island under the 1.8.9 sky, drawn by the same renderer as
//! the game. Each launcher page has its own camera framing; switching pages
//! glides the camera there, and the player's head follows the pointer.
use crate::{launcher::Page, network::MeshUpdate, terrain::Registry};
use horizon_protocol_47::{nbt::Item, play::PositionLook, player_list::Profile};
use horizon_world_189::{
    BlockState, ColumnData, ColumnUpdate, World,
    entities::{Entities, Entity},
};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

const fn block(id: u16, meta: u16) -> BlockState {
    BlockState(id << 4 | meta)
}

const STONE: BlockState = block(1, 0);
const GRASS: BlockState = block(2, 0);
const DIRT: BlockState = block(3, 0);
const GRAVEL: BlockState = block(13, 0);
const LOG: BlockState = block(17, 0);
const LEAVES: BlockState = block(18, 0);
const TALL_GRASS: BlockState = block(31, 1);
const DANDELION: BlockState = block(37, 0);
const POPPY: BlockState = block(38, 0);
const LAVA: BlockState = block(11, 0);
const OBSIDIAN: BlockState = block(49, 0);
const NETHERRACK: BlockState = block(87, 0);
const SOUL_SAND: BlockState = block(88, 0);
const GLOWSTONE: BlockState = block(89, 0);
const PURPLE_GLASS: BlockState = block(95, 10);
const NETHER_BRICK: BlockState = block(112, 0);
const NETHER_BRICK_FENCE: BlockState = block(113, 0);
/// Fully grown.
const NETHER_WART: BlockState = block(115, 3);
const END_STONE: BlockState = block(121, 0);
const DRAGON_EGG: BlockState = block(122, 0);
const QUARTZ_ORE: BlockState = block(153, 0);

/// The launcher's live scenes (`Toggles::launcher_scene` 1 to 3; 0 is the
/// still artwork, which needs no world).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Overworld,
    Nether,
    End,
}

impl Scene {
    pub fn of(setting: u8) -> Option<Scene> {
        match setting {
            1 => Some(Scene::Overworld),
            2 => Some(Scene::Nether),
            3 => Some(Scene::End),
            _ => None,
        }
    }

    /// The scene's sky: noon over the Overworld; the Nether's haze
    /// (`WorldProviderHell.getFogColor`) and the End's void without a sun.
    pub fn sky(self, camera: PositionLook) -> crate::sky::State {
        let (yaw, pitch) = (camera.yaw.to_radians(), camera.pitch.to_radians());
        let look = glam::Vec3::new(
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let mut state = crate::sky::state(
            6000,
            0.0,
            0.8,
            8,
            look,
            camera.position[1],
            false,
            crate::sky::Weather::default(),
        );
        let (sky, fog, stars) = match self {
            Scene::Overworld => return state,
            Scene::Nether => ([0.2, 0.03, 0.03], [0.2, 0.03, 0.03], 0.0),
            Scene::End => ([0.07, 0.03, 0.12], [0.16, 0.08, 0.22], 0.7),
        };
        state.sky = sky;
        state.fog = fog;
        state.stars = stars;
        state.sunrise = None;
        state.clear_sky = 0.0;
        state
    }
}

/// The island's top surface; the player stands on it at the centre.
const TOP: i32 = 64;
const FEET: [f64; 3] = [0.5, TOP as f64 + 1.0, 0.5];
const RADIUS: f32 = 6.5;

/// A fixed hash for the island's shape, so it is the same every launch.
fn noise(x: i32, z: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (z as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// The scene's island and the archipelago behind it. Every block sits in
/// the four columns round the origin and is meshed once, so the launcher
/// draws a little more terrain but does no more work per frame. The
/// cameras all sit in front of the player (positive x, within ten blocks
/// and a few blocks up), so tall features and the floating islets stand
/// behind and below them, where every page sees them as backdrop.
///
/// Overworld: grass over a deep, tapering underside flecked with ore and
/// hung with vines; a pond spilling over the edge as a waterfall; a big oak
/// with mushrooms; flowers of every kind; a mossy ruin; three islets (a
/// birch grove, a pumpkin patch, a ruined pillar) and drifting rocks.
/// Nether: netherrack with quartz, glowstone growing above and hanging
/// below, soul sand and wart, a lavafall, a broken nether-brick bridge out
/// to an islet, drifting netherrack. End: end stone islets ringed by
/// obsidian spikes of different heights with purple crystal crowns, and the
/// dragon egg on its pedestal.
pub fn world(scene: Scene) -> World {
    let mut world = World::default();
    for x in -2..=1 {
        for z in -2..=1 {
            world.apply(ColumnUpdate::Data {
                x,
                z,
                full: true,
                data: Box::new(ColumnData {
                    sections: Default::default(),
                    biomes: Some(Box::new([1; 256])),
                }),
            });
        }
    }
    island(&mut world, scene, [0, TOP, 0], RADIUS, 1.9, 1);
    // Flowers and grass on the main island, kept off the player's spot.
    if scene == Scene::Overworld {
        let r = RADIUS as i32;
        for x in -r..=r {
            for z in -r..=r {
                if x * x + z * z <= 4 || x * x + z * z > (r - 1) * (r - 1) {
                    continue;
                }
                if world.block(x, TOP, z).unwrap_or_default() != GRASS
                    || world.block(x, TOP + 1, z).unwrap_or_default() != AIR
                {
                    continue;
                }
                let roll = noise(x, z, 4);
                let plant = match roll {
                    r if r < 0.05 => Some(POPPY),
                    r if r < 0.08 => Some(DANDELION),
                    r if r < 0.11 => Some(block(38, 1 + (noise(z, x, 9) * 8.0) as u16)),
                    r if r < 0.22 => Some(TALL_GRASS),
                    _ => None,
                };
                if let Some(plant) = plant {
                    world.set_block(x, TOP + 1, z, plant);
                }
            }
        }
    }
    match scene {
        Scene::Overworld => overworld(&mut world),
        Scene::Nether => nether(&mut world),
        Scene::End => end(&mut world),
    }
    world
}

const AIR: BlockState = block(0, 0);
const WATER: BlockState = block(9, 0);
/// Flowing water and lava falling straight down (`BlockLiquid` level 8).
const WATER_FALL: BlockState = block(8, 8);
const LAVA_FALL: BlockState = block(10, 8);
const BIRCH_LOG: BlockState = block(17, 2);
const BIRCH_LEAVES: BlockState = block(18, 2);
const MOSSY_COBBLE: BlockState = block(48, 0);
const STONE_BRICK: BlockState = block(98, 0);
const MOSSY_BRICK: BlockState = block(98, 1);
const CRACKED_BRICK: BlockState = block(98, 2);
const PUMPKIN: BlockState = block(86, 0);
const BROWN_MUSHROOM: BlockState = block(39, 0);
const RED_MUSHROOM: BlockState = block(40, 0);
const SUGAR_CANE: BlockState = block(83, 0);
const ORES: [BlockState; 5] = [
    block(16, 0),
    block(15, 0),
    block(16, 0),
    block(14, 0),
    block(56, 0),
];

/// One island: a noisy disc of top blocks over a body that tapers to a point
/// below, `taper` blocks deep per block in from the edge.
fn island(
    world: &mut World,
    scene: Scene,
    [cx, top, cz]: [i32; 3],
    radius: f32,
    taper: f32,
    salt: u32,
) {
    let r = radius as i32 + 1;
    for dx in -r..=r {
        for dz in -r..=r {
            let (x, z) = (cx + dx, cz + dz);
            if !(-32..32).contains(&x) || !(-32..32).contains(&z) {
                continue;
            }
            let edge = radius - 0.8 + noise(x, z, salt) * 1.2;
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            if d > edge {
                continue;
            }
            let depth = ((edge - d) * taper + noise(x, z, salt + 1) * 2.0) as i32 + 1;
            for y in top - depth..=top {
                let fleck = noise(x * 7 + y, z * 3 - y, salt + 2);
                let state = match (scene, top - y) {
                    (Scene::Overworld, 0) => GRASS,
                    (Scene::Overworld, 1 | 2) => DIRT,
                    (Scene::Overworld, _) if fleck < 0.035 => {
                        ORES[(fleck * 1000.0) as usize % ORES.len()]
                    }
                    (Scene::Overworld, _) if fleck < 0.10 => GRAVEL,
                    (Scene::Overworld, _) => STONE,
                    (Scene::Nether, depth) if depth > 1 && fleck < 0.09 => QUARTZ_ORE,
                    (Scene::Nether, _) => NETHERRACK,
                    (Scene::End, _) => END_STONE,
                };
                world.set_block(x, y, z, state);
            }
        }
    }
}

/// A few blocks drifting on their own: `(x, y, z, size)` clusters.
fn rocks(world: &mut World, top: BlockState, body: BlockState, at: &[(i32, i32, i32, i32)]) {
    for &(x, y, z, size) in at {
        world.set_block(x, y, z, top);
        if size > 1 {
            world.set_block(x, y - 1, z, body);
            world.set_block(x + 1, y - 1, z, body);
        }
        if size > 2 {
            world.set_block(x, y - 2, z, body);
            world.set_block(x, y - 1, z + 1, body);
        }
    }
}

/// An oak or birch: a trunk `height` tall and a rounded crown.
fn tree(
    world: &mut World,
    [tx, ty, tz]: [i32; 3],
    height: i32,
    log: BlockState,
    leaves: BlockState,
) {
    for y in ty..ty + height {
        world.set_block(tx, y, tz, log);
    }
    let crown = ty + height - 3;
    for y in crown..=ty + height {
        let reach: i32 = if y >= ty + height - 1 { 1 } else { 2 };
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                let corner = dx.abs() == reach && dz.abs() == reach;
                if corner && (y == ty + height || noise(tx + dx, tz + dz, y as u32) < 0.5) {
                    continue;
                }
                if (dx, dz) != (0, 0) || y >= ty + height {
                    world.set_block(tx + dx, y, tz + dz, leaves);
                }
            }
        }
    }
}

/// Vines down the outside of the main island's underside, on the far side.
fn vines(world: &mut World) {
    for (x, z, facing) in [
        (-7, 0, 8u16),
        (-7, 2, 8),
        (-6, -4, 8),
        (-3, -7, 1),
        (0, -7, 1),
        (2, -7, 1),
    ] {
        let mut y = TOP - 1;
        let length = 3 + (noise(x, z, 21) * 4.0) as i32;
        while y > TOP - 1 - length {
            if world.block(x, y, z).unwrap_or_default() != AIR {
                break;
            }
            world.set_block(x, y, z, block(106, facing));
            y -= 1;
        }
    }
}

/// The Overworld's features, all clear of the player and the cameras.
fn overworld(world: &mut World) {
    // A big oak behind the player, mushrooms in its shade.
    tree(world, [-3, TOP + 1, -3], 6, LOG, LEAVES);
    world.set_block(-2, TOP + 1, -4, BROWN_MUSHROOM);
    world.set_block(-4, TOP + 1, -2, RED_MUSHROOM);
    // A pond that spills over the far edge as a waterfall.
    for (x, z) in [(-4, 1), (-5, 1), (-4, 2), (-5, 2), (-5, 0)] {
        world.set_block(x, TOP + 1, z, AIR);
        world.set_block(x, TOP, z, WATER);
    }
    world.set_block(-6, TOP + 1, -2, SUGAR_CANE);
    world.set_block(-6, TOP + 2, -2, SUGAR_CANE);
    for x in -7..=-6 {
        for z in 1..=2 {
            world.set_block(x, TOP, z, if x == -6 { WATER } else { WATER_FALL });
        }
    }
    for y in TOP - 16..TOP {
        for z in 1..=2 {
            if world.block(-7, y, z).unwrap_or_default() == AIR {
                world.set_block(-7, y, z, WATER_FALL);
            }
        }
    }
    vines(world);
    // Islets where each page's camera sees them in the open part of its
    // frame (worked out from `Shot::camera`): a great island with a
    // waterfall, an oak and a ruin high up for Home; a pumpkin patch low
    // for Servers; birch groves for Mods and Settings; a ruined tower for
    // News; rocks drifting between.
    let [gx, gy, gz] = GREAT;
    island(world, Scene::Overworld, GREAT, 4.6, 2.0, 30);
    tree(world, [gx - 1, gy + 1, gz - 1], 7, LOG, LEAVES);
    for (dx, dz, h) in [(2, -2, 4), (1, 2, 2), (3, 0, 3)] {
        for y in gy + 1..gy + 1 + h {
            let state = if noise(gx + dx, y, 7) < 0.4 {
                MOSSY_BRICK
            } else {
                STONE_BRICK
            };
            world.set_block(gx + dx, y, gz + dz, state);
        }
    }
    world.set_block(gx - 2, gy + 1, gz + 2, block(38, 2));
    world.set_block(gx, gy + 1, gz + 2, POPPY);
    world.set_block(gx - 3, gy + 1, gz, DANDELION);
    // Its waterfall pours off the side the cameras face.
    for dz in 0..=1 {
        world.set_block(gx + 3, gy, gz + dz, WATER);
        world.set_block(gx + 3, gy + 1, gz + dz, AIR);
        for y in gy - 20..=gy {
            if world.block(gx + 4, y, gz + dz).unwrap_or_default() == AIR {
                world.set_block(gx + 4, y, gz + dz, WATER_FALL);
            }
        }
    }
    let [sx, sy, sz] = SERVERS;
    island(world, Scene::Overworld, SERVERS, 2.8, 1.6, 40);
    for (dx, dz) in [(0, 0), (1, 1), (-1, -1)] {
        world.set_block(sx + dx, sy + 1, sz + dz, PUMPKIN);
    }
    world.set_block(sx + 1, sy + 1, sz - 1, TALL_GRASS);
    let [mx, my, mz] = MODS;
    island(world, Scene::Overworld, MODS, 2.8, 1.6, 45);
    tree(world, [mx, my + 1, mz], 5, BIRCH_LOG, BIRCH_LEAVES);
    world.set_block(mx + 1, my + 1, mz + 2, DANDELION);
    let [tx, ty, tz] = SETTINGS;
    island(world, Scene::Overworld, SETTINGS, 3.0, 1.6, 50);
    tree(world, [tx, ty + 1, tz], 5, BIRCH_LOG, BIRCH_LEAVES);
    world.set_block(tx + 2, ty + 1, tz - 1, block(38, 3));
    world.set_block(tx - 2, ty + 1, tz + 1, POPPY);
    let [nx, ny, nz] = NEWS;
    island(world, Scene::Overworld, NEWS, 2.8, 1.7, 60);
    for y in ny + 1..=ny + 10 {
        let height = y - ny - 1;
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            // The tower crumbles: fewer of its four corners near the top.
            if height > 6 && noise(dx, dz, y as u32) < (height - 6) as f32 * 0.22 {
                continue;
            }
            let state = match noise(nx + dx, y, (nz + dz) as u32) {
                n if n < 0.35 => MOSSY_BRICK,
                n if n < 0.5 => CRACKED_BRICK,
                _ => STONE_BRICK,
            };
            world.set_block(nx + dx, y, nz + dz, state);
        }
    }
    world.set_block(nx - 1, ny + 1, nz + 2, MOSSY_COBBLE);
    rocks(
        world,
        GRASS,
        STONE,
        &[
            (-9, TOP + 2, 3, 2),
            (-15, TOP + 3, -9, 1),
            (-6, TOP - 4, 7, 3),
            (-4, TOP + 9, -12, 2),
            (5, TOP + 7, -14, 1),
            (-15, TOP + 1, 9, 2),
            (9, TOP + 9, -8, 1),
        ],
    );
}

/// Islet centres (x, top, z) on the pages' lines of sight.
const GREAT: [i32; 3] = [-19, TOP + 4, -15];
const SERVERS: [i32; 3] = [-12, TOP + 7, -9];
const MODS: [i32; 3] = [-14, TOP + 7, -1];
const SETTINGS: [i32; 3] = [-12, TOP + 4, 12];
const NEWS: [i32; 3] = [10, TOP + 1, -12];

/// The Nether's features, all clear of the player and the cameras.
fn nether(world: &mut World) {
    // Glowstone stacked up behind the player, left.
    for (x, z, h) in [
        (-3, -3, 3),
        (-4, -3, 2),
        (-3, -4, 2),
        (-2, -4, 1),
        (-4, -2, 1),
    ] {
        for y in TOP + 1..=TOP + h {
            world.set_block(x, y, z, GLOWSTONE);
        }
    }
    // Soul sand set into the ground with wart growing on part of it.
    for (x, z) in [
        (-4, 1),
        (-3, 1),
        (-4, 2),
        (-3, 2),
        (-2, 2),
        (-3, 3),
        (-5, 2),
    ] {
        world.set_block(x, TOP, z, SOUL_SAND);
        if (x + z) % 2 == 0 {
            world.set_block(x, TOP + 1, z, NETHER_WART);
        }
    }
    // A lava pool one block down that spills off the far edge.
    for (x, z) in [(-5, -1), (-6, -1), (-5, 0), (-6, 0)] {
        world.set_block(x, TOP, z, LAVA);
        world.set_block(x, TOP - 1, z, NETHERRACK);
    }
    for y in TOP - 14..=TOP {
        for z in -1..=0 {
            if world.block(-7, y, z).unwrap_or_default() == AIR {
                world.set_block(-7, y, z, LAVA_FALL);
            }
        }
    }
    // Glowstone hanging under the island and the islet.
    for (x, z, len) in [(-2, 1, 3), (1, -2, 2), (-1, -1, 4), (2, 2, 2), (-10, -9, 3)] {
        let mut y = TOP;
        while y > TOP - 30 && world.block(x, y, z).unwrap_or_default() != AIR {
            y -= 1;
        }
        for dy in 0..len {
            world.set_block(x, y - dy, z, GLOWSTONE);
        }
    }
    // Islets at the pages' spots: a fortress fragment on the great one with
    // a broken bridge reaching toward it, glowstone groves on the others,
    // and a ruined nether-brick tower for News.
    island(world, Scene::Nether, GREAT, 3.8, 1.8, 60);
    for (x, h) in [(-13, 5), (-12, 3), (-11, 4), (-10, 2)] {
        for y in GREAT[1] + 1..=GREAT[1] + h {
            world.set_block(GREAT[0] + x + 12, y, GREAT[2] - 1, NETHER_BRICK);
        }
    }
    world.set_block(GREAT[0] - 1, GREAT[1] + 6, GREAT[2] - 1, NETHER_BRICK_FENCE);
    world.set_block(GREAT[0] + 1, GREAT[1] + 5, GREAT[2] - 1, NETHER_BRICK_FENCE);
    for step in 0..5 {
        if step == 3 {
            continue;
        }
        let (x, z) = (GREAT[0] + 4 + step, GREAT[2] + 1 + step / 2);
        world.set_block(x, GREAT[1], z, NETHER_BRICK);
        if step % 2 == 0 {
            world.set_block(x, GREAT[1] + 1, z, NETHER_BRICK_FENCE);
        }
    }
    for spot in [SERVERS, MODS, SETTINGS] {
        island(world, Scene::Nether, spot, 2.8, 1.6, (spot[2] + 100) as u32);
        for (dx, dz, h) in [(0, 0, 3), (1, 0, 1), (0, 1, 2)] {
            for y in spot[1] + 1..=spot[1] + h {
                world.set_block(spot[0] + dx, y, spot[2] + dz, GLOWSTONE);
            }
        }
    }
    island(world, Scene::Nether, NEWS, 2.8, 1.7, 76);
    for y in NEWS[1] + 1..=NEWS[1] + 9 {
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            if y > NEWS[1] + 6 && noise(dx, dz, y as u32) < 0.5 {
                continue;
            }
            world.set_block(NEWS[0] + dx, y, NEWS[2] + dz, NETHER_BRICK);
        }
    }
    world.set_block(NEWS[0], NEWS[1] + 10, NEWS[2], NETHER_BRICK_FENCE);
    for y in GREAT[1] - 20..GREAT[1] {
        for x in GREAT[0] - 1..=GREAT[0] {
            if world.block(x, y, GREAT[2] + 4).unwrap_or_default() == AIR {
                world.set_block(x, y, GREAT[2] + 4, LAVA_FALL);
            }
        }
    }
    rocks(
        world,
        NETHERRACK,
        NETHERRACK,
        &[
            (-14, TOP - 4, 4, 3),
            (-8, TOP + 7, 2, 1),
            (-3, TOP + 10, -12, 2),
            (-15, TOP + 8, -15, 2),
        ],
    );
    world.set_block(-14, TOP - 6, 4, GLOWSTONE);
}

/// The End's features, all clear of the player and the cameras.
fn end(world: &mut World) {
    // The egg on its pedestal, ringed by purple glass.
    world.set_block(3, TOP + 1, -2, OBSIDIAN);
    world.set_block(3, TOP + 2, -2, DRAGON_EGG);
    // A spike on the main island and islets ringed with more, each crowned
    // by a purple crystal.
    let spikes: [(i32, i32, i32, i32); 7] = [
        (-3, TOP, -3, 7),
        (GREAT[0], GREAT[1] - 4, GREAT[2], 13),
        (SERVERS[0], SERVERS[1], SERVERS[2], 9),
        (MODS[0], MODS[1], MODS[2], 11),
        (SETTINGS[0], SETTINGS[1], SETTINGS[2], 8),
        (NEWS[0], NEWS[1] - 1, NEWS[2], 14),
        (-6, TOP + 7, -14, 6),
    ];
    for (i, &(x, base, z, h)) in spikes.iter().enumerate() {
        if i > 0 {
            island(world, Scene::End, [x, base, z], 2.6, 1.4, 80 + i as u32);
        }
        for y in base + 1..=base + h {
            world.set_block(x, y, z, OBSIDIAN);
            if h > 8 && y < base + h - 2 {
                world.set_block(x + 1, y, z, OBSIDIAN);
                world.set_block(x, y, z + 1, OBSIDIAN);
                world.set_block(x + 1, y, z + 1, OBSIDIAN);
            }
        }
        world.set_block(x, base + h + 1, z, PURPLE_GLASS);
        world.set_block(x, base + h + 2, z, PURPLE_GLASS);
    }
    // Chorus-like stalks: purple glass with a side branch, behind the player.
    for (x, z, h) in [(-4, 1, 3), (-1, -4, 2), (-5, -1, 4)] {
        for y in TOP + 1..=TOP + h {
            world.set_block(x, y, z, PURPLE_GLASS);
        }
        world.set_block(x - 1, TOP + h, z, PURPLE_GLASS);
    }
    rocks(
        world,
        END_STONE,
        END_STONE,
        &[
            (-8, TOP + 5, 2, 2),
            (-7, TOP - 5, -8, 3),
            (1, TOP + 8, -10, 1),
        ],
    );
}

/// The island's meshes, one per column.
pub fn meshes(registry: &Registry, world: &World) -> Vec<MeshUpdate> {
    let origin = [0, 0, 0];
    world
        .columns()
        .map(|(key, _)| MeshUpdate {
            key,
            origin,
            mesh: Some(registry.mesh_column(world, key, origin)),
            latency: std::time::Duration::ZERO,
        })
        .collect()
}

/// A camera framing around the player: the angle around them (0 is in
/// front, degrees), distance, eye height above the chest, and how far right
/// of the player the camera looks, which moves them left of centre so the
/// page has room on the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub angle: f32,
    pub distance: f32,
    pub height: f32,
    pub shift: f32,
}

impl Shot {
    pub fn of(page: Page) -> Self {
        let (angle, distance, height, shift) = match page {
            Page::Home => (30.0, 3.5, -0.1, 1.35),
            Page::Servers => (68.0, 7.5, 2.0, 3.3),
            Page::News => (-38.0, 6.2, 0.1, 2.7),
            Page::Mods => (100.0, 9.5, 3.2, 4.6),
            Page::Settings => (140.0, 6.8, 4.2, 2.6),
        };
        Self {
            angle,
            distance,
            height,
            shift,
        }
    }

    fn lerp(self, to: Shot, t: f32) -> Shot {
        if t >= 1.0 {
            return to;
        }
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Shot {
            angle: mix(self.angle, to.angle),
            distance: mix(self.distance, to.distance),
            height: mix(self.height, to.height),
            shift: mix(self.shift, to.shift),
        }
    }

    /// The camera for this framing, `drift` degrees around.
    pub fn camera(self, drift: f32) -> PositionLook {
        let chest = [FEET[0], FEET[1] + 1.1, FEET[2]];
        let a = f64::from(self.angle + drift).to_radians();
        let d = f64::from(self.distance);
        let eye = [
            chest[0] + a.sin() * d,
            chest[1] + f64::from(self.height),
            chest[2] + a.cos() * d,
        ];
        // Screen right, facing the chest, is (-forward.z, 0, forward.x).
        let (fx, fz) = (chest[0] - eye[0], chest[2] - eye[2]);
        let len = (fx * fx + fz * fz).sqrt().max(1e-6);
        let shift = f64::from(self.shift);
        let target = [
            chest[0] - fz / len * shift,
            chest[1],
            chest[2] + fx / len * shift,
        ];
        let (x, y, z) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
        let flat = (x * x + z * z).sqrt();
        PositionLook {
            position: eye,
            yaw: (-x).atan2(z).to_degrees() as f32,
            pitch: (-y).atan2(flat).to_degrees() as f32,
        }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Seconds a page change takes to glide the camera.
const GLIDE: f32 = 0.9;

pub struct Arena {
    world: World,
    scene: Scene,
    started: Instant,
    page: Page,
    from: Shot,
    changed: Instant,
    player: Entity,
    /// The signed-in player's profile with skin textures, once fetched.
    profile: Arc<Mutex<Option<(u128, Arc<Profile>)>>>,
    /// Meshes go to the renderer once.
    pub meshed: bool,
}

impl Arena {
    pub fn new() -> Self {
        let mut tracked = Entities::default();
        tracked.apply(horizon_protocol_47::entities::EntityPacket::SpawnPlayer {
            id: 0,
            uuid: 0,
            position: [0; 3],
            yaw: 0,
            pitch: 0,
            held_item: 0,
            metadata: vec![],
        });
        let mut player = tracked.get(0).cloned().expect("SpawnPlayer makes a player");
        player.skin_parts = 0x7f;
        player.position = FEET;
        player.previous = FEET;
        player.equipment[0] = Some(Item {
            id: 276,
            count: 1,
            damage: 0,
            nbt: None,
        });
        Self {
            world: world(Scene::Overworld),
            scene: Scene::Overworld,
            started: Instant::now(),
            page: Page::Home,
            from: Shot::of(Page::Home),
            changed: Instant::now(),
            player,
            profile: Arc::new(Mutex::new(None)),
            meshed: false,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn scene(&self) -> Scene {
        self.scene
    }

    /// Rebuild the island for `scene`; its meshes go up again.
    pub fn set_scene(&mut self, scene: Scene) {
        if scene != self.scene {
            self.scene = scene;
            self.world = world(scene);
            self.meshed = false;
        }
    }

    /// Show this player's own skin: fetch their profile in the background.
    /// The lookup is public (Mojang's profile service) and takes no token.
    pub fn show_skin(&self, uuid: u128) {
        if self
            .profile
            .lock()
            .is_ok_and(|p| p.as_ref().is_some_and(|(u, _)| *u == uuid))
        {
            return;
        }
        let shared = self.profile.clone();
        let _ = std::thread::Builder::new()
            .name("Arena skin".into())
            .spawn(move || {
                if let Some(profile) = crate::skins::profile(uuid)
                    && let Ok(mut slot) = shared.lock()
                {
                    *slot = Some((uuid, Arc::new(profile)));
                }
            });
    }

    /// The camera framing now, gliding from the last page's.
    fn shot(&mut self, page: Page) -> Shot {
        let t = ease(self.changed.elapsed().as_secs_f32() / GLIDE);
        let current = self.from.lerp(Shot::of(self.page), t);
        if page != self.page {
            self.from = current;
            self.page = page;
            self.changed = Instant::now();
            return current;
        }
        current
    }

    /// This frame's camera and player. `pointer` is the mouse across the
    /// window, -1 to 1 each way.
    pub fn frame(&mut self, page: Page, pointer: (f32, f32)) -> (PositionLook, Entity) {
        let seconds = self.started.elapsed().as_secs_f32();
        let shot = self.shot(page);
        let drift = (seconds * 0.12).sin() * 7.0;
        let camera = shot.camera(drift);
        let player = &mut self.player;
        // Face the camera, turned a little for a three-quarter pose; the head
        // turns toward the pointer (screen right is the player's left).
        let (dx, dz) = (camera.position[0] - FEET[0], camera.position[2] - FEET[2]);
        let face = (-dx).atan2(dz).to_degrees() as f32;
        let body = face - 24.0;
        let head = face - pointer.0.clamp(-1.0, 1.0) * 40.0;
        let pitch = pointer.1.clamp(-1.0, 1.0) * 25.0;
        player.body_yaw = body;
        player.previous_body_yaw = body;
        player.yaw = body;
        player.head_yaw = head;
        player.previous_head_yaw = head;
        player.pitch = pitch;
        player.previous_pitch = pitch;
        player.age = (seconds * 20.0) as u32;
        if let Ok(profile) = self.profile.lock()
            && let Some((uuid, profile)) = profile.as_ref()
        {
            player.uuid = *uuid;
            player.profile = Some(profile.clone());
        }
        (camera, self.player.clone())
    }

    /// The fetched profile for the renderer's skin loader.
    pub fn own(&self) -> Option<(u128, Arc<Profile>)> {
        self.profile.lock().ok().and_then(|p| p.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_island_is_solid_under_the_player_and_floats() {
        let world = world(Scene::Overworld);
        assert_eq!(world.block(0, TOP, 0), Some(GRASS));
        assert_eq!(world.block(0, TOP + 1, 0), Some(BlockState(0)));
        assert!(
            world
                .block(0, TOP - 3, 0)
                .is_some_and(|b| b != BlockState(0))
        );
        // Air under the point and beyond the edge.
        assert_eq!(world.block(0, TOP - 20, 0), Some(BlockState(0)));
        assert_eq!(world.block(9, TOP, 9), Some(BlockState(0)));
        assert_eq!(world.block(-3, TOP + 2, -3), Some(LOG));
        // The same island every launch.
        let again = super::world(Scene::Overworld);
        for x in -8..8 {
            for z in -8..8 {
                assert_eq!(world.block(x, TOP, z), again.block(x, TOP, z));
            }
        }
    }

    #[test]
    fn every_scene_leaves_the_player_a_clear_spot_on_solid_ground() {
        for scene in [Scene::Overworld, Scene::Nether, Scene::End] {
            let world = world(scene);
            // Solid under the feet, nothing in the body's two blocks or around them.
            assert!(world.block(0, TOP, 0).is_some_and(|b| b != BlockState(0)));
            for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                for y in TOP + 1..=TOP + 2 {
                    assert_eq!(
                        world.block(x, y, z),
                        Some(BlockState(0)),
                        "{scene:?} {x},{y},{z}"
                    );
                }
            }
            assert_eq!(world.block(0, TOP - 20, 0), Some(BlockState(0)));
            // The sky never carries a sun over the Nether and the End.
            let camera = Shot::of(Page::Home).camera(0.0);
            let sky = scene.sky(camera);
            assert_eq!(
                sky.clear_sky,
                if scene == Scene::Overworld {
                    sky.clear_sky
                } else {
                    0.0
                }
            );
        }
        // The lava pool spills off the far edge as a lavafall.
        assert_eq!(world(Scene::Nether).block(-5, TOP, 0), Some(LAVA));
        assert_eq!(world(Scene::Nether).block(-7, TOP - 5, 0), Some(LAVA_FALL));
        assert_eq!(world(Scene::End).block(3, TOP + 2, -2), Some(DRAGON_EGG));
    }

    #[test]
    fn every_page_frames_the_player_left_of_centre() {
        for page in Page::ALL {
            let shot = Shot::of(page);
            let camera = shot.camera(0.0);
            let eye = camera.position;
            let (yaw, pitch) = (camera.yaw.to_radians(), camera.pitch.to_radians());
            let forward = [
                -yaw.sin() * pitch.cos(),
                -pitch.sin(),
                yaw.cos() * pitch.cos(),
            ];
            let right = [-forward[2], 0.0, forward[0]];
            let chest = [FEET[0], FEET[1] + 1.1, FEET[2]];
            let to = [
                (chest[0] - eye[0]) as f32,
                (chest[1] - eye[1]) as f32,
                (chest[2] - eye[2]) as f32,
            ];
            let ahead: f32 = (0..3).map(|i| to[i] * forward[i]).sum();
            let across: f32 = (0..3).map(|i| to[i] * right[i]).sum();
            assert!(ahead > 1.0, "{page:?}: the player is in front");
            assert!(across < -0.5, "{page:?}: the player is left of centre");
            assert!(
                eye[1] > chest[1] - 1.0,
                "{page:?}: not from below the island"
            );
        }
    }

    #[test]
    fn changing_page_glides_from_where_the_camera_was() {
        let mut arena = Arena::new();
        let home = arena.shot(Page::Home);
        assert_eq!(home, Shot::of(Page::Home));
        // The first frame on a new page starts where the last one was.
        let start = arena.shot(Page::Servers);
        assert_eq!(start, home);
        arena.changed = Instant::now() - std::time::Duration::from_secs(5);
        assert_eq!(arena.shot(Page::Servers), Shot::of(Page::Servers));
    }
}
