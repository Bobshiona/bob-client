//! `EffectRenderer` for critical hits: `EntityCrit2FX` emitters spawning
//! `EntityCritFX` particles, the crit trail of flying arrows, and
//! `EntityDiggingFX` block-break particles. Ticked at 20 Hz on the window
//! thread and drawn as camera-facing quads.
use crate::{models::Texture, terrain::Vertex};
use glam::{Mat4, Vec3};
use horizon_physics_189::{Aabb, Vec3 as DVec3, shapes};
use horizon_world_189::World;
use std::collections::HashMap;

/// Reusable, bounded shape snapshots. Unknown cells defer movement during a
/// world-write tick instead of treating an unavailable world as empty air.
#[derive(Default)]
struct CollisionCache {
    cells: HashMap<[i32; 3], (u64, Vec<Aabb>)>,
    generation: u64,
    scratch: Vec<Aabb>,
}
const MAX_COLLISION_CELLS: usize = 32_768;
impl CollisionCache {
    fn begin(&mut self, available: bool) {
        if available {
            self.generation = self.generation.wrapping_add(1);
            if self.cells.len() > MAX_COLLISION_CELLS / 2 {
                self.cells
                    .retain(|_, (g, _)| self.generation.wrapping_sub(*g) <= 2);
            }
        }
    }
    fn move_particle(&mut self, p: &mut Particle, motion: [f64; 3], world: Option<&World>) -> bool {
        let [x, y, z] = p.position;
        let bounds = shapes::bb([x - 0.1, y, z - 0.1], [x + 0.1, y + 0.2, z + 0.1]);
        let mask = shapes::add_coord(bounds, motion[0], motion[1], motion[2]);
        let low = shapes::lo(mask).map(shapes::floor);
        let high = shapes::hi(mask).map(|v| shapes::floor(v + 1.0));
        if (0..3).any(|a| i64::from(high[a]) - i64::from(low[a]) > 8) {
            return false;
        }
        self.scratch.clear();
        for x in low[0]..high[0] {
            for z in low[2]..high[2] {
                for y in low[1].saturating_sub(1)..high[1] {
                    let at = [x, y, z];
                    if let Some(world) = world {
                        if !self.cells.contains_key(&at) && self.cells.len() >= MAX_COLLISION_CELLS
                        {
                            return false;
                        }
                        let (g, boxes) = self.cells.entry(at).or_default();
                        if *g != self.generation {
                            boxes.clear();
                            if let Some(state) = world.block(x, y, z) {
                                shapes::collision_boxes(
                                    world,
                                    at,
                                    state,
                                    shapes::bb(
                                        [
                                            f64::from(x) - 1.0,
                                            f64::from(y) - 1.0,
                                            f64::from(z) - 1.0,
                                        ],
                                        [
                                            f64::from(x) + 2.0,
                                            f64::from(y) + 2.0,
                                            f64::from(z) + 2.0,
                                        ],
                                    ),
                                    boxes,
                                );
                            }
                            *g = self.generation;
                        }
                    }
                    let Some((_, boxes)) = self.cells.get(&at) else {
                        return false;
                    };
                    self.scratch.extend_from_slice(boxes);
                }
            }
        }
        let slide = horizon_physics_189::slide(
            bounds,
            DVec3::new(motion[0], motion[1], motion[2]),
            &self.scratch,
        );
        let moved = slide.movement.components();
        for a in 0..3 {
            p.position[a] += moved[a];
            p.motion[a] = if motion[a] == moved[a] {
                motion[a]
            } else {
                0.0
            };
        }
        p.on_ground = slide.on_ground;
        true
    }
}

use horizon_world_189::entities::{Entity, Kind};

pub enum Event {
    Explosion(horizon_protocol_47::effects::Explosion),
    Particle(horizon_protocol_47::effects::Particle),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Crit,
    Digging,
    Smoke,
    NormalExplosion,
    LargeExplosion,
    /// Bob's Kill Effects: scripted motion (`Fx`).
    Fx,
}

/// A Kill Effect particle's own motion: gravity (blocks/tick², negative
/// rises), drag kept per tick, a pull toward a point (Black Hole), and
/// whether it plays the firework spark's eight frames.
#[derive(Clone, Copy)]
struct Fx {
    gravity: f64,
    drag: f64,
    pull: Option<([f64; 3], f64)>,
    spark: bool,
    /// Colour fades to this over its life.
    fade: [f32; 3],
    start: [f32; 3],
}

struct Huge {
    position: [f64; 3],
    age: u32,
}

struct Particle {
    style: Style,
    position: [f64; 3],
    previous: [f64; 3],
    motion: [f64; 3],
    age: u32,
    max_age: u32,
    color: [f32; 3],
    scale: f32,
    texture: u8,
    /// `EntityDiggingFX`: the block texture layer and its 4-pixel jitter.
    block: Option<(u32, [f32; 2])>,
    on_ground: bool,
    fx: Option<Fx>,
}

struct Emitter {
    entity: i32,
    magic: bool,
    age: u8,
}

pub struct Particles {
    /// `particleSetting` (Particles: All, Decreased, Minimal).
    pub setting: u8,
    particles: Vec<Particle>,
    emitters: Vec<Emitter>,
    seed: u64,
    huge: Vec<Huge>,
    collision: CollisionCache,
    /// Kill Effects still to fire: ticks to wait, effect, where.
    scheduled: Vec<(u32, u8, [f64; 3])>,
    /// Loot Beams: 0 off, 1 valuables, 2 every drop.
    pub beams: u8,
    beam_clock: u32,
}

/// Entities the local player just hit (Hit Effect), filled by the network
/// thread and drained by the game thread.
pub static HITS: std::sync::Mutex<Vec<i32>> = std::sync::Mutex::new(Vec::new());

/// Loot Beams' colour for a dropped item, `None` when it is not worth one
/// (with `all`, every drop gets a pale one).
pub fn beam_colour(id: i16, all: bool) -> Option<[f32; 3]> {
    Some(match id {
        // Diamonds and diamond gear.
        264 | 57 | 276..=279 | 310..=313 => [0.35, 0.95, 1.0],
        // Gold, golden apples and gold gear.
        266 | 41 | 322 | 283..=286 | 314..=317 => [1.0, 0.82, 0.2],
        // Emeralds.
        388 | 133 => [0.3, 1.0, 0.45],
        // Heads.
        397 => [1.0, 0.3, 0.3],
        // Pearls and eyes.
        368 | 381 => [0.75, 0.4, 1.0],
        // Iron.
        265 | 42 => [0.92, 0.92, 0.95],
        _ if all => [0.85, 0.85, 0.85],
        _ => return None,
    })
}

impl Default for Particles {
    fn default() -> Self {
        Self {
            setting: 0,
            particles: Vec::new(),
            emitters: Vec::new(),
            seed: 0x2545_F491_4F6C_DD1D,
            huge: Vec::new(),
            collision: CollisionCache::default(),
            scheduled: Vec::new(),
            beams: 0,
            beam_clock: 0,
        }
    }
}

/// `EffectRenderer` keeps at most 4000 particles per layer.
const MAX_PARTICLES: usize = 4000;

impl Particles {
    /// F3's `P:`.
    pub fn len(&self) -> usize {
        self.particles.len()
    }

    fn gaussian(&mut self) -> f64 {
        (-2.0 * self.random().max(f64::MIN_POSITIVE).ln()).sqrt()
            * (std::f64::consts::TAU * self.random()).cos()
    }

    /// `RenderGlobal.spawnEntityFX` for a particle not spawned at any
    /// range: Minimal spawns none, Decreased one in three fewer.
    fn allowed(&mut self) -> bool {
        match self.setting {
            0 => true,
            1 => self.random() * 3.0 >= 1.0,
            _ => false,
        }
    }

    pub fn event(&mut self, event: &Event, camera: [f64; 3]) {
        match event {
            Event::Explosion(e) => {
                let at = e.position.map(f64::from);
                if self.allowed() {
                    self.visual(if e.strength >= 2.0 { 2 } else { 1 }, at, [0.0; 3]);
                }
                for &block in e.blocks.iter().take(MAX_PARTICLES / 2) {
                    let point = block.map(|v| f64::from(v) + self.random());
                    let delta: [f64; 3] = std::array::from_fn(|a| point[a] - at[a]);
                    let distance = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
                    if distance <= 0.0 || e.strength <= 0.0 {
                        continue;
                    }
                    let speed = 0.5 / (distance / f64::from(e.strength) + 0.1)
                        * (self.random() * self.random() + 0.3);
                    let motion = delta.map(|v| v / distance * speed);
                    if self.allowed() {
                        self.visual(0, std::array::from_fn(|a| (point[a] + at[a]) / 2.0), motion);
                    }
                    if self.allowed() {
                        self.visual(11, point, motion);
                    }
                }
            }
            Event::Particle(p) => {
                let at = p.position.map(f64::from);
                let distance = (0..3).map(|a| (at[a] - camera[a]).powi(2)).sum::<f64>();
                if distance
                    > if p.long_distance {
                        256.0f64.powi(2)
                    } else {
                        32.0f64.powi(2)
                    }
                {
                    return;
                }
                // handleParticles: long-distance particles ignore the
                // setting (ignoreRange), the rest are filtered per particle.
                if p.count == 0 {
                    if p.long_distance || self.allowed() {
                        self.visual(p.id, at, p.offset.map(|v| f64::from(v * p.speed)));
                    }
                } else {
                    for _ in 0..p.count.min(MAX_PARTICLES as i32) {
                        let position = std::array::from_fn(|a| {
                            at[a] + self.gaussian() * f64::from(p.offset[a])
                        });
                        let speed = std::array::from_fn(|_| self.gaussian() * f64::from(p.speed));
                        if p.long_distance || self.allowed() {
                            self.visual(p.id, position, speed);
                        }
                    }
                }
            }
        }
    }

    fn visual(&mut self, id: i32, at: [f64; 3], speed: [f64; 3]) {
        if !at.iter().chain(&speed).all(|v| v.is_finite()) {
            return;
        }
        if id == 2 {
            if self.huge.len() < 64 {
                self.huge.push(Huge {
                    position: at,
                    age: 0,
                });
            }
            return;
        }
        let style = match id {
            0 => Style::NormalExplosion,
            1 => Style::LargeExplosion,
            11 | 12 => Style::Smoke,
            _ => return,
        };
        let (motion, color, scale, max_age) = match style {
            Style::LargeExplosion => (
                [0.0; 3],
                (self.random() * 0.6 + 0.4) as f32,
                20.0 * (1.0 - speed[0] as f32 * 0.5),
                6 + (self.random() * 4.0) as u32,
            ),
            Style::NormalExplosion => (
                speed.map(|v| v + (self.random() * 2.0 - 1.0) * 0.050_000_000_745_058_06),
                (self.random() * 0.3 + 0.7) as f32,
                (self.random() * self.random() * 6.0 + 1.0) as f32,
                (16.0 / (self.random() * 0.8 + 0.2)) as u32 + 2,
            ),
            _ => {
                // EntitySmokeFX starts from EntityFX's normalized random velocity.
                let mut motion: [f64; 3] =
                    std::array::from_fn(|_| (self.random() * 2.0 - 1.0) * 0.4);
                let length = motion.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
                let f = (self.random() + self.random() + 1.0) * 0.15;
                for a in 0..3 {
                    motion[a] = motion[a] / length * f * 0.4;
                }
                motion[1] += 0.1;
                for a in 0..3 {
                    motion[a] = motion[a] * 0.100_000_001_490_116_12 + speed[a];
                }
                let multiplier = if id == 12 { 2.5 } else { 1.0 };
                let color = (self.random() * 0.3) as f32;
                let scale = ((self.random() * 0.5 + 0.5) * 2.0 * 0.75 * multiplier) as f32;
                let age = (8.0 / (self.random() * 0.8 + 0.2)) as u32;
                (
                    motion,
                    color,
                    scale,
                    (age as f32 * multiplier as f32) as u32,
                )
            }
        };
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        self.particles.push(Particle {
            style,
            position: at,
            previous: at,
            motion,
            age: 0,
            max_age: max_age.max(1),
            color: [color; 3],
            scale,
            texture: 7,
            block: None,
            on_ground: false,
            fx: None,
        });
    }

    fn update_visual(p: &mut Particle, world: Option<&World>, cache: &mut CollisionCache) -> bool {
        p.previous = p.position;
        if p.age >= p.max_age {
            return false;
        }
        if p.style == Style::LargeExplosion {
            p.age += 1;
            return true;
        }
        p.age += 1;
        let before_y = p.position[1];
        let mut motion = p.motion;
        motion[1] += 0.004;
        if !cache.move_particle(p, motion, world) {
            return true;
        }
        p.texture = (7i32 - (p.age * 8 / p.max_age) as i32).max(0) as u8;
        if p.style == Style::Smoke && before_y == p.position[1] {
            p.motion[0] *= 1.1;
            p.motion[2] *= 1.1;
        }
        let drag = if p.style == Style::Smoke {
            0.959_999_978_542_327_9
        } else {
            0.899_999_976_158_142_1
        };
        for value in &mut p.motion {
            *value *= drag;
        }
        if p.on_ground {
            p.motion[0] *= 0.699_999_988_079_071;
            p.motion[2] *= 0.699_999_988_079_071;
        }
        true
    }

    /// `Math.random()` stand-in.
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `onCriticalHit`/`onEnchantmentCritical` or S0B animation 4 and 5.
    pub fn emit(&mut self, entity: i32, magic: bool) {
        if self.emitters.len() < 64 {
            self.emitters.push(Emitter {
                entity,
                magic,
                age: 0,
            });
        }
    }

    /// `EntityCritFX` (and its magic variant) at `at` with `speed`.
    fn crit(&mut self, at: [f64; 3], speed: [f64; 3], magic: bool) {
        // EntityParticleEmitter spawns through spawnParticle, so the
        // setting applies.
        if !self.allowed() {
            return;
        }
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        // EntityFX(world, x, y, z, xSpeed, ySpeed, zSpeed).
        let mut motion = [0.0; 3];
        for (axis, value) in motion.iter_mut().enumerate() {
            *value = speed[axis] + (self.random() * 2.0 - 1.0) * 0.4;
        }
        let f = (self.random() + self.random() + 1.0) * 0.15;
        let length = motion.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
        for value in &mut motion {
            *value = *value / length * f * 0.4;
        }
        motion[1] += 0.1;
        // EntityCritFX: damp the random part, add 40% of the given speed.
        for (axis, value) in motion.iter_mut().enumerate() {
            *value = *value * 0.1 + speed[axis] * 0.4;
        }
        let grey = (self.random() * 0.3 + 0.6) as f32;
        let color = if magic {
            [grey * 0.3, grey * 0.8, grey]
        } else {
            [grey; 3]
        };
        let scale = ((self.random() * 0.5 + 0.5) * 2.0 * 0.75) as f32;
        let max_age = (6.0 / (self.random() * 0.8 + 0.6)) as u32;
        let mut particle = Particle {
            style: Style::Crit,
            position: at,
            previous: at,
            motion,
            age: 0,
            max_age,
            color,
            scale,
            texture: if magic { 66 } else { 65 },
            block: None,
            on_ground: false,
            fx: None,
        };
        // The constructor runs one onUpdate.
        if Self::update(&mut particle) {
            self.particles.push(particle);
        }
    }

    /// `addBlockDestroyEffects`: 64 `EntityDiggingFX` on a 4x4x4 grid in
    /// the block, each flung from its centre. `layer` is the block's
    /// particle texture and `color` its tint.
    pub fn destroy(&mut self, at: [i32; 3], layer: u32, color: [f32; 3]) {
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    let offset = [i, j, k].map(|n| (f64::from(n) + 0.5) / 4.0);
                    let position: [f64; 3] =
                        std::array::from_fn(|axis| f64::from(at[axis]) + offset[axis]);
                    let speed = offset.map(|v| v - 0.5);
                    self.digging(position, speed, layer, color);
                }
            }
        }
    }

    fn digging(&mut self, at: [f64; 3], speed: [f64; 3], layer: u32, color: [f32; 3]) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        // EntityFX(world, x, y, z, xSpeed, ySpeed, zSpeed).
        let mut motion = [0.0; 3];
        for (axis, value) in motion.iter_mut().enumerate() {
            *value = speed[axis] + (self.random() * 2.0 - 1.0) * 0.4;
        }
        let f = (self.random() + self.random() + 1.0) * 0.15;
        let length = motion.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
        for value in &mut motion {
            *value = *value / length * f * 0.4;
        }
        motion[1] += 0.1;
        let scale = ((self.random() * 0.5 + 0.5) * 2.0 / 2.0) as f32;
        let max_age = (4.0 / (self.random() * 0.9 + 0.1)) as u32;
        let jitter = [(self.random() * 3.0) as f32, (self.random() * 3.0) as f32];
        self.particles.push(Particle {
            style: Style::Digging,
            position: at,
            previous: at,
            motion,
            age: 0,
            max_age,
            color: color.map(|c| c * 0.6),
            scale,
            texture: 0,
            block: Some((layer, jitter)),
            on_ground: false,
            fx: None,
        });
    }

    /// `EntityFX.onUpdate` for block particles: gravity, block collision,
    /// drag and ground friction.
    fn update_digging(
        particle: &mut Particle,
        world: Option<&World>,
        cache: &mut CollisionCache,
    ) -> bool {
        particle.previous = particle.position;
        if particle.age >= particle.max_age {
            return false;
        }
        particle.age += 1;
        let mut motion = particle.motion;
        motion[1] -= 0.04;
        if !cache.move_particle(particle, motion, world) {
            return true;
        }
        for value in &mut particle.motion {
            *value *= 0.98;
        }
        if particle.on_ground {
            particle.motion[0] *= 0.7;
            particle.motion[2] *= 0.7;
        }
        true
    }

    /// `EntityCritFX.onUpdate`; false once it has expired.
    fn update(particle: &mut Particle) -> bool {
        particle.previous = particle.position;
        if particle.age >= particle.max_age {
            return false;
        }
        particle.age += 1;
        for axis in 0..3 {
            particle.position[axis] += particle.motion[axis];
        }
        particle.color[1] *= 0.96;
        particle.color[2] *= 0.9;
        for value in &mut particle.motion {
            *value *= 0.699_999_988_079_071;
        }
        particle.motion[1] -= 0.019_999_999_552_965_164;
        true
    }

    /// One client tick: emitters burst around their entity for three ticks,
    /// critical arrows trail, particles move and expire.
    pub fn tick(&mut self, entities: &[(i32, Entity)], world: Option<&horizon_world_189::World>) {
        self.collision.begin(world.is_some());
        let mut huge = std::mem::take(&mut self.huge);
        huge.retain_mut(|h| {
            for _ in 0..6 {
                let at = h
                    .position
                    .map(|v| v + (self.random() - self.random()) * 4.0);
                self.visual(1, at, [f64::from(h.age) / 8.0, 0.0, 0.0]);
            }
            h.age += 1;
            h.age < 8
        });
        self.huge = huge;
        let mut emitters = std::mem::take(&mut self.emitters);
        emitters.retain_mut(|emitter| {
            let Some((_, entity)) = entities.iter().find(|(id, _)| *id == emitter.entity) else {
                return false;
            };
            let (width, height) = if entity.child { (0.3, 0.9) } else { (0.6, 1.8) };
            for _ in 0..16 {
                let d = [
                    self.random() * 2.0 - 1.0,
                    self.random() * 2.0 - 1.0,
                    self.random() * 2.0 - 1.0,
                ];
                if d.iter().map(|v| v * v).sum::<f64>() <= 1.0 {
                    let at = [
                        entity.position[0] + d[0] * width / 4.0,
                        entity.position[1] + height / 2.0 + d[1] * height / 4.0,
                        entity.position[2] + d[2] * width / 4.0,
                    ];
                    self.crit(at, [d[0], d[1] + 0.2, d[2]], emitter.magic);
                }
            }
            emitter.age += 1;
            emitter.age < 3
        });
        self.emitters = emitters;
        for (_, entity) in entities {
            if entity.kind == Kind::Object(50) && entity.age < 80 {
                let [x, y, z] = entity.position;
                self.visual(11, [x, y + 0.5, z], [0.0; 3]);
            }
            if entity.kind == Kind::Object(60) && entity.critical && !entity.stuck {
                let [mx, my, mz] = entity.motion;
                for k in 0..4 {
                    let k = f64::from(k) / 4.0;
                    let at = [
                        entity.position[0] + mx * k,
                        entity.position[1] + my * k,
                        entity.position[2] + mz * k,
                    ];
                    self.crit(at, [-mx, -my + 0.2, -mz], false);
                }
            }
        }
        // Loot Beams: sparks rising over valuable drops, a few a tick.
        self.beam_clock = self.beam_clock.wrapping_add(1);
        if self.beams != 0 && self.setting != 2 {
            let mut out = Vec::new();
            for (_, e) in entities.iter().take(256) {
                let Some(item) = &e.item else { continue };
                let Some(colour) = beam_colour(item.id, self.beams == 2) else {
                    continue;
                };
                let jitter = [self.random() - 0.5, self.random() - 0.5];
                fx(
                    &mut out,
                    [
                        e.position[0] + jitter[0] * 0.15,
                        e.position[1] + 0.2,
                        e.position[2] + jitter[1] * 0.15,
                    ],
                    [
                        jitter[0] * 0.004,
                        0.07 + self.random() * 0.03,
                        jitter[1] * 0.004,
                    ],
                    26,
                    0,
                    colour,
                    [colour[0] * 0.4, colour[1] * 0.4, colour[2] * 0.4],
                    0.45,
                    (-0.002, 0.97, true),
                    None,
                );
            }
            let over = (self.particles.len() + out.len()).saturating_sub(MAX_PARTICLES);
            self.particles.drain(..over.min(self.particles.len()));
            self.particles.extend(out);
        }
        let mut scheduled = std::mem::take(&mut self.scheduled);
        scheduled.retain_mut(|(wait, kind, at)| {
            if *wait == 0 {
                self.kill_stage(*kind, *at);
                false
            } else {
                *wait -= 1;
                true
            }
        });
        self.scheduled.extend(scheduled);
        self.particles.retain_mut(|particle| {
            if particle.fx.is_some() {
                Self::update_fx(particle)
            } else if particle.block.is_some() {
                Self::update_digging(particle, world, &mut self.collision)
            } else if particle.style == Style::Crit {
                Self::update(particle)
            } else {
                Self::update_visual(particle, world, &mut self.collision)
            }
        });
    }

    fn update_fx(particle: &mut Particle) -> bool {
        particle.previous = particle.position;
        if particle.age >= particle.max_age {
            return false;
        }
        particle.age += 1;
        let Some(fx) = particle.fx else {
            return false;
        };
        if let Some((to, strength)) = fx.pull {
            for axis in 0..3 {
                particle.motion[axis] += (to[axis] - particle.position[axis]) * strength;
            }
        }
        for axis in 0..3 {
            particle.position[axis] += particle.motion[axis];
            particle.motion[axis] *= fx.drag;
        }
        particle.motion[1] -= fx.gravity;
        let t = particle.age as f32 / particle.max_age as f32;
        particle.color = std::array::from_fn(|c| fx.start[c] + (fx.fade[c] - fx.start[c]) * t);
        true
    }

    fn unit(&mut self) -> [f64; 3] {
        loop {
            let d = [
                self.random() * 2.0 - 1.0,
                self.random() * 2.0 - 1.0,
                self.random() * 2.0 - 1.0,
            ];
            let l = d.iter().map(|v| v * v).sum::<f64>();
            if l > 0.01 && l <= 1.0 {
                let l = l.sqrt();
                return d.map(|v| v / l);
            }
        }
    }

    /// Hit Effect where a hit landed (`at`, the target's middle): 1 sparks,
    /// 2 a ring, 3 both. Local only; Minimal particles shows none.
    pub fn hit_effect(&mut self, kind: u8, at: [f64; 3]) {
        if self.setting == 2 || kind == 0 {
            return;
        }
        let mut out = Vec::new();
        if kind & 1 != 0 {
            for _ in 0..14 {
                let d = self.unit();
                fx(
                    &mut out,
                    at,
                    d.map(|v| v * 0.28),
                    8 + (self.random() * 6.0) as u32,
                    0,
                    [1.0, 0.95, 0.75],
                    [1.0, 0.45, 0.15],
                    0.8,
                    (0.02, 0.82, true),
                    None,
                );
            }
        }
        if kind & 2 != 0 {
            for k in 0..24 {
                let a = f64::from(k) / 24.0 * std::f64::consts::TAU;
                fx(
                    &mut out,
                    at,
                    [a.cos() * 0.22, 0.0, a.sin() * 0.22],
                    7,
                    0,
                    [1.0, 1.0, 1.0],
                    [0.5, 0.7, 1.0],
                    0.9,
                    (0.0, 0.8, false),
                    None,
                );
            }
        }
        let over = (self.particles.len() + out.len()).saturating_sub(MAX_PARTICLES);
        self.particles.drain(..over.min(self.particles.len()));
        self.particles.extend(out);
    }

    /// Emote Stage on the music: a ring of light runs out across the floor
    /// on every bar, and every fourth bar (`big`) sparks rise from it too.
    pub fn beat_burst(&mut self, feet: [f64; 3], big: bool) {
        if self.setting == 2 {
            return;
        }
        const PALETTE: [[f32; 3]; 4] = [
            [0.27, 0.55, 1.0],
            [0.66, 0.36, 1.0],
            [0.2, 0.85, 0.8],
            [1.0, 0.78, 0.3],
        ];
        let at = [feet[0], feet[1] + 0.06, feet[2]];
        let mut out = Vec::new();
        let n = if big { 40 } else { 28 };
        for k in 0..n {
            let a = f64::from(k) / f64::from(n) * std::f64::consts::TAU;
            let color = PALETTE[k as usize % 4];
            fx(
                &mut out,
                at,
                [a.cos() * 0.16, 0.0, a.sin() * 0.16],
                if big { 14 } else { 10 },
                0,
                color,
                color.map(|v| v * 0.4),
                if big { 1.3 } else { 0.9 },
                (0.0, 0.86, false),
                None,
            );
        }
        if big {
            for k in 0..20 {
                let d = self.unit();
                let color = PALETTE[k % 4];
                fx(
                    &mut out,
                    at,
                    [d[0] * 0.06, 0.14 + d[1].abs() * 0.12, d[2] * 0.06],
                    18 + (self.random() * 10.0) as u32,
                    0,
                    [1.0, 1.0, 1.0],
                    color,
                    0.9,
                    (0.01, 0.9, false),
                    None,
                );
            }
        }
        let over = (self.particles.len() + out.len()).saturating_sub(MAX_PARTICLES);
        self.particles.drain(..over.min(self.particles.len()));
        self.particles.extend(out);
    }

    /// Combo Ink: a brush stroke from the last hit to this one, hanging in
    /// the air and fading; it thickens and warms from cobalt through violet
    /// to gold as the combo grows.
    pub fn ink(&mut self, from: [f64; 3], to: [f64; 3], combo: u32) {
        if self.setting == 2 {
            return;
        }
        let t = (combo.saturating_sub(1) as f32 / 6.0).min(1.0);
        let color = if t < 0.5 {
            let u = t * 2.0;
            [0.27 + 0.45 * u, 0.55 - 0.25 * u, 1.0]
        } else {
            let u = (t - 0.5) * 2.0;
            [0.72 + 0.28 * u, 0.3 + 0.55 * u, 1.0 - 0.75 * u]
        };
        let span =
            ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2) + (to[2] - from[2]).powi(2))
                .sqrt();
        let steps = ((span * 40.0) as usize).clamp(24, 160);
        let mut out = Vec::with_capacity(steps);
        for k in 0..=steps {
            let u = k as f64 / steps as f64;
            // A brush lifts off at both ends: thinner at the tips.
            let width = (u * std::f64::consts::PI).sin() as f32;
            let at = [
                from[0] + (to[0] - from[0]) * u,
                from[1] + (to[1] - from[1]) * u + (u * std::f64::consts::PI).sin() * 0.25,
                from[2] + (to[2] - from[2]) * u,
            ];
            fx(
                &mut out,
                at,
                [0.0, 0.004, 0.0],
                26 + (u * 10.0) as u32,
                0,
                color,
                [color[0] * 0.5, color[1] * 0.5, color[2] * 0.6],
                (1.4 + 1.4 * t) * (0.35 + 0.65 * width),
                (0.0, 0.96, false),
                None,
            );
        }
        let over = (self.particles.len() + out.len()).saturating_sub(MAX_PARTICLES);
        self.particles.drain(..over.min(self.particles.len()));
        self.particles.extend(out);
    }

    /// Bob's Kill Effects at a body's feet (`at`): 1 Lightning, 2 Soul Rise,
    /// 3 Confetti, 4 Black Hole, 5 Crimson Burst, 6 Gold Rain. Purely
    /// visual and local; Minimal particles shows none.
    pub fn kill_effect(&mut self, kind: u8, at: [f64; 3]) {
        if self.setting == 2 {
            return;
        }
        self.kill_stage(kind, at);
        match kind {
            // Soul Rise keeps rising for a second; Black Hole bursts once
            // its ring has drawn in; Gold Rain keeps falling.
            2 => (1..=4).for_each(|k| self.scheduled.push((k * 4, 20 + kind, at))),
            4 => self.scheduled.push((16, 40, at)),
            6 => (1..=6).for_each(|k| self.scheduled.push((k * 3, 60, at))),
            _ => {}
        }
    }

    fn kill_stage(&mut self, stage: u8, at: [f64; 3]) {
        let [x, y, z] = at;
        let mut out = Vec::new();
        match stage {
            // Lightning: a forked bolt from the sky to the body, a flash
            // ring at its foot and embers.
            1 => {
                let (mut bx, mut bz) = (x, z);
                for step in 0..48 {
                    let h = y + 12.0 - f64::from(step) * 0.25;
                    bx += (self.random() - 0.5) * 0.35;
                    bz += (self.random() - 0.5) * 0.35;
                    let t = f64::from(step) / 48.0;
                    let (cx, cz) = (bx + (x - bx) * t * t, bz + (z - bz) * t * t);
                    fx(
                        &mut out,
                        [cx, h, cz],
                        [0.0; 3],
                        6,
                        0,
                        [0.85, 0.92, 1.0],
                        [0.35, 0.45, 1.0],
                        2.2,
                        (0.0, 0.5, false),
                        None,
                    );
                    if step % 9 == 4 {
                        // A fork.
                        let d = self.unit();
                        for k in 1..6 {
                            let k = f64::from(k) * 0.22;
                            fx(
                                &mut out,
                                [cx + d[0] * k, h - k * 0.6, cz + d[2] * k],
                                [0.0; 3],
                                5,
                                0,
                                [0.7, 0.8, 1.0],
                                [0.2, 0.3, 0.9],
                                1.4,
                                (0.0, 0.5, false),
                                None,
                            );
                        }
                    }
                }
                for k in 0..40 {
                    let a = f64::from(k) / 40.0 * std::f64::consts::TAU;
                    fx(
                        &mut out,
                        [x, y + 0.1, z],
                        [a.cos() * 0.32, 0.02, a.sin() * 0.32],
                        12,
                        0,
                        [1.0, 1.0, 1.0],
                        [0.4, 0.5, 1.0],
                        1.6,
                        (0.0, 0.82, false),
                        None,
                    );
                }
                for _ in 0..30 {
                    let d = self.unit();
                    fx(
                        &mut out,
                        [x, y + 0.5, z],
                        [d[0] * 0.25, d[1].abs() * 0.35, d[2] * 0.25],
                        22 + (self.random() * 12.0) as u32,
                        0,
                        [1.0, 0.95, 0.7],
                        [1.0, 0.4, 0.1],
                        1.1,
                        (0.04, 0.9, true),
                        None,
                    );
                }
            }
            // Soul Rise: pale wisps spiralling up out of the body.
            2 | 22 => {
                for k in 0..14 {
                    let a = self.random() * std::f64::consts::TAU;
                    let r = 0.25 + self.random() * 0.2;
                    let h = y + 0.2 + self.random() * 1.6;
                    let spin = if k % 2 == 0 { 0.06 } else { -0.06 };
                    fx(
                        &mut out,
                        [x + a.cos() * r, h, z + a.sin() * r],
                        [-a.sin() * spin, 0.06 + self.random() * 0.04, a.cos() * spin],
                        34 + (self.random() * 16.0) as u32,
                        (self.random() * 3.0) as u8,
                        [0.75, 0.95, 1.0],
                        [0.2, 0.35, 0.8],
                        1.8,
                        (-0.002, 0.96, false),
                        None,
                    );
                }
            }
            // Confetti: a bright burst that flutters down.
            3 => {
                const COLORS: [[f32; 3]; 6] = [
                    [1.0, 0.25, 0.35],
                    [1.0, 0.85, 0.2],
                    [0.3, 0.9, 0.45],
                    [0.25, 0.6, 1.0],
                    [0.85, 0.4, 1.0],
                    [1.0, 0.55, 0.15],
                ];
                for k in 0..90 {
                    let d = self.unit();
                    let c = COLORS[k % COLORS.len()];
                    fx(
                        &mut out,
                        [x, y + 1.2, z],
                        [d[0] * 0.38, d[1].abs() * 0.45 + 0.15, d[2] * 0.38],
                        40 + (self.random() * 25.0) as u32,
                        0,
                        c,
                        c,
                        1.1,
                        (0.012, 0.88, true),
                        None,
                    );
                }
            }
            // Black Hole: a dark ring that spirals into the body...
            4 => {
                let centre = [x, y + 1.0, z];
                for k in 0..70 {
                    let a = f64::from(k) / 70.0 * std::f64::consts::TAU;
                    let r = 2.2 + self.random() * 0.6;
                    let h = y + 0.2 + self.random() * 1.8;
                    fx(
                        &mut out,
                        [x + a.cos() * r, h, z + a.sin() * r],
                        [-a.sin() * 0.18, 0.0, a.cos() * 0.18],
                        18,
                        (self.random() * 4.0) as u8 + 4,
                        [0.45, 0.2, 0.85],
                        [0.05, 0.0, 0.12],
                        2.0,
                        (0.0, 0.86, false),
                        Some((centre, 0.03)),
                    );
                }
            }
            // ...then bursts out of it.
            40 => {
                for _ in 0..60 {
                    let d = self.unit();
                    fx(
                        &mut out,
                        [x, y + 1.0, z],
                        d.map(|v| v * 0.55),
                        18 + (self.random() * 10.0) as u32,
                        0,
                        [0.95, 0.85, 1.0],
                        [0.4, 0.1, 0.8],
                        1.1,
                        (0.0, 0.84, true),
                        None,
                    );
                }
            }
            // Crimson Burst: a red flash and a ring of dust settling.
            5 => {
                for _ in 0..70 {
                    let d = self.unit();
                    fx(
                        &mut out,
                        [x, y + 1.0, z],
                        [d[0] * 0.3, d[1] * 0.3 + 0.12, d[2] * 0.3],
                        26 + (self.random() * 14.0) as u32,
                        (self.random() * 3.0) as u8,
                        [0.95, 0.08, 0.12],
                        [0.3, 0.0, 0.02],
                        1.6,
                        (0.02, 0.86, false),
                        None,
                    );
                }
                for k in 0..36 {
                    let a = f64::from(k) / 36.0 * std::f64::consts::TAU;
                    fx(
                        &mut out,
                        [x, y + 0.05, z],
                        [a.cos() * 0.22, 0.0, a.sin() * 0.22],
                        20,
                        0,
                        [0.9, 0.1, 0.1],
                        [0.25, 0.0, 0.0],
                        1.2,
                        (0.0, 0.85, false),
                        None,
                    );
                }
            }
            // Gold Rain: coins tumble out of the air over the body.
            6 | 60 => {
                for _ in 0..16 {
                    let a = self.random() * std::f64::consts::TAU;
                    let r = self.random() * 1.2;
                    fx(
                        &mut out,
                        [
                            x + a.cos() * r,
                            y + 3.2 + self.random() * 0.8,
                            z + a.sin() * r,
                        ],
                        [0.0, -0.05, 0.0],
                        28 + (self.random() * 10.0) as u32,
                        0,
                        [1.0, 0.85, 0.25],
                        [0.9, 0.55, 0.05],
                        1.1,
                        (0.02, 0.95, true),
                        None,
                    );
                }
            }
            _ => {}
        }
        let over = (self.particles.len() + out.len()).saturating_sub(MAX_PARTICLES);
        self.particles.drain(..over.min(self.particles.len()));
        self.particles.extend(out);
    }

    /// `EntityFX.renderParticle` quads, growing to full size as
    /// `EntityCritFX.renderParticle` does.
    pub fn draw(
        &self,
        out: &mut Vec<Vertex>,
        partial: f32,
        origin: [i64; 3],
        yaw: f32,
        pitch: f32,
    ) {
        let facing =
            Mat4::from_rotation_y((-yaw).to_radians()) * Mat4::from_rotation_x(pitch.to_radians());
        let right = facing.transform_vector3(Vec3::X);
        let up = facing.transform_vector3(Vec3::Y);
        let texel = 1.0 / crate::models::LAYER_SIZE as f32;
        for particle in &self.particles {
            let grow = if matches!(
                particle.style,
                Style::Digging | Style::LargeExplosion | Style::NormalExplosion | Style::Fx
            ) {
                1.0
            } else {
                ((particle.age as f32 + partial) / particle.max_age.max(1) as f32 * 32.0)
                    .clamp(0.0, 1.0)
            };
            let size = 0.1 * particle.scale * grow;
            let p = f64::from(partial);
            let at = Vec3::from_array(std::array::from_fn(|a| {
                (particle.previous[a] + (particle.position[a] - particle.previous[a]) * p
                    - origin[a] as f64) as f32
            }));
            let texture = match particle.fx {
                // ParticleFirework.Spark: frames 160..167, last first.
                Some(fx) if fx.spark => {
                    160 + 7
                        - ((particle.age as f32 + partial) * 8.0 / particle.max_age.max(1) as f32)
                            .clamp(0.0, 7.0) as u8
                }
                _ => particle.texture,
            };
            let (u, v) = (f32::from(texture % 16) * 8.0, f32::from(texture / 16) * 8.0);
            let corners = [
                at - right * size - up * size,
                at + right * size - up * size,
                at + right * size + up * size,
                at - right * size + up * size,
            ];
            // Block particles show a 4-pixel patch of the block texture.
            let (uv, layer) = match particle.block {
                Some((layer, [x, y])) => {
                    let (u, v) = (x / 4.0 * 16.0, y / 4.0 * 16.0);
                    (
                        [[u, v + 4.0], [u + 4.0, v + 4.0], [u + 4.0, v], [u, v]],
                        layer,
                    )
                }
                None if particle.style == Style::LargeExplosion => {
                    let frame = (((particle.age as f32 + partial) * 15.0 / particle.max_age as f32)
                        as u32)
                        .min(15);
                    let u = (frame % 4) as f32 * 32.0;
                    let v = (frame / 4) as f32 * 32.0;
                    (
                        [
                            [u, v + 31.968],
                            [u + 31.968, v + 31.968],
                            [u + 31.968, v],
                            [u, v],
                        ],
                        Texture::Explosion as u32,
                    )
                }
                None => (
                    [[u, v + 8.0], [u + 8.0, v + 8.0], [u + 8.0, v], [u, v]],
                    Texture::Particles as u32,
                ),
            };
            for i in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
                out.push(Vertex {
                    position: corners[i].to_array(),
                    uv: uv[i].map(|c| c * texel),
                    layer,
                    color: particle.color,
                    hurt: 0.0,
                });
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn fx(
    out: &mut Vec<Particle>,
    at: [f64; 3],
    motion: [f64; 3],
    life: u32,
    texture: u8,
    color: [f32; 3],
    fade: [f32; 3],
    scale: f32,
    fx: (f64, f64, bool),
    pull: Option<([f64; 3], f64)>,
) {
    out.push(Particle {
        style: Style::Fx,
        position: at,
        previous: at,
        motion,
        age: 0,
        max_age: life.max(1),
        color,
        scale,
        texture,
        block: None,
        on_ground: false,
        fx: Some(Fx {
            gravity: fx.0,
            drag: fx.1,
            pull,
            spark: fx.2,
            fade,
            start: color,
        }),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kill_effect_draws_and_clears_itself() {
        for kind in 1..=6 {
            let mut p = Particles::default();
            p.kill_effect(kind, [0.0, 64.0, 0.0]);
            let mut peak = p.particles.len();
            for _ in 0..30 {
                p.tick(&[], None);
                peak = peak.max(p.particles.len());
            }
            assert!(peak >= 30, "effect {kind} spawned only {peak}");
            let mut vertices = Vec::new();
            p.draw(&mut vertices, 0.5, [0; 3], 0.0, 0.0);
            assert!(
                vertices
                    .iter()
                    .all(|v| v.position.iter().chain(&v.uv).all(|v| v.is_finite()))
            );
            for _ in 0..200 {
                p.tick(&[], None);
            }
            assert!(
                p.particles.is_empty() && p.scheduled.is_empty(),
                "effect {kind} lingers"
            );
        }
        let mut minimal = Particles {
            setting: 2,
            ..Particles::default()
        };
        minimal.kill_effect(3, [0.0; 3]);
        assert!(minimal.particles.is_empty());
    }

    #[test]
    fn huge_explosion_emits_six_children_for_eight_ticks_then_expires() {
        let mut p = Particles::default();
        p.visual(2, [0.0; 3], [0.0; 3]);
        for _ in 0..8 {
            p.tick(&[], None);
        }
        assert!(p.huge.is_empty());
        assert!(p.particles.len() >= 36 && p.particles.len() <= 48);
        let mut vertices = Vec::new();
        p.draw(&mut vertices, 0.5, [0; 3], 0.0, 0.0);
        assert!(!vertices.is_empty());
        assert!(
            vertices
                .iter()
                .all(|v| v.position.iter().chain(&v.uv).all(|v| v.is_finite()))
        );
        assert!(
            vertices
                .iter()
                .all(|v| v.layer == Texture::Explosion as u32)
        );
        for _ in 0..20 {
            p.tick(&[], None);
        }
        assert!(p.particles.is_empty());
    }

    #[test]
    fn packet_count_zero_velocity_distance_and_budget() {
        use horizon_protocol_47::effects::Particle;
        let mut p = Particles::default();
        let mut packet = Particle {
            id: 11,
            long_distance: false,
            position: [0.0; 3],
            offset: [1.0, 2.0, 3.0],
            speed: 2.0,
            count: 0,
            data: vec![],
        };
        p.event(&Event::Particle(packet.clone()), [100.0; 3]);
        assert_eq!(p.len(), 0);
        p.event(&Event::Particle(packet.clone()), [0.0; 3]);
        assert_eq!(p.len(), 1);
        for (a, expected) in [2.0, 4.0, 6.0].iter().enumerate() {
            assert!((p.particles[0].motion[a] - expected).abs() < 0.1);
        }
        packet.count = i32::MAX;
        p.event(&Event::Particle(packet), [0.0; 3]);
        assert_eq!(p.len(), MAX_PARTICLES);
        for _ in 0..120 {
            p.tick(&[], Some(&World::default()));
        }
        assert!(p.particles.is_empty());
    }

    fn floor_world() -> World {
        let mut world = World::default();
        world.apply(horizon_world_189::ColumnUpdate::Data {
            x: 0,
            z: 0,
            full: true,
            data: Box::new(horizon_world_189::ColumnData {
                sections: std::array::from_fn(|_| None),
                biomes: None,
            }),
        });
        world.set_block(4, 3, 4, horizon_world_189::BlockState(1 << 4));
        world
    }

    #[test]
    fn cached_floor_clips_fast_fragments_through_busy_world_ticks() {
        let mut world = floor_world();
        let mut p = Particles::default();
        p.digging([4.5, 5.0, 4.5], [0.0; 3], 0, [1.0; 3]);
        p.particles[0].motion = [0.0, -2.0, 0.0];
        p.particles[0].max_age = 100;
        p.tick(&[], Some(&world));
        assert_eq!(p.particles[0].position[1], 4.0);
        for _ in 0..5 {
            p.tick(&[], None);
        }
        assert_eq!(p.particles[0].position[1], 4.0);
        assert!(p.particles[0].on_ground);
        assert_eq!(p.particles[0].age, 6);
        world.set_block(4, 3, 4, horizon_world_189::BlockState(0));
        p.tick(&[], Some(&world));
        assert!(
            p.particles[0].position[1] < 4.0,
            "fresh snapshot removes stale floor"
        );
    }

    #[test]
    fn missing_collision_snapshot_defers_instead_of_falling_through_floor() {
        let mut p = Particles::default();
        p.digging([4.5, 4.2, 4.5], [0.0; 3], 0, [1.0; 3]);
        p.particles[0].motion = [0.0, -1.0, 0.0];
        p.tick(&[], None);
        assert_eq!(p.particles[0].position, [4.5, 4.2, 4.5]);
        assert_eq!(p.particles[0].age, 1);
        p.tick(&[], Some(&floor_world()));
        assert_eq!(p.particles[0].position[1], 4.0);
    }

    #[test]
    fn crit_bursts_last_three_ticks_and_particles_expire() {
        let mut particles = Particles::default();
        let entities = vec![(7, {
            let mut packet_entities = horizon_world_189::entities::Entities::default();
            packet_entities.apply(horizon_protocol_47::entities::EntityPacket::SpawnMob {
                id: 7,
                kind: 54,
                position: [0, 2048, 0],
                yaw: 0,
                pitch: 0,
                head_yaw: 0,
                metadata: Vec::new(),
            });
            packet_entities.get(7).unwrap().clone()
        })];
        particles.emit(7, true);
        particles.tick(&entities, None);
        let first = particles.len();
        assert!(first > 0 && first <= 16);
        particles.tick(&entities, None);
        particles.tick(&entities, None);
        assert!(particles.emitters.is_empty());
        assert!(particles.particles.iter().all(|p| p.texture == 66));
        for _ in 0..20 {
            particles.tick(&entities, None);
        }
        assert_eq!(particles.len(), 0);
    }

    #[test]
    fn block_breaks_spawn_sixty_four_falling_particles() {
        let mut particles = Particles::default();
        particles.destroy([0, 64, 0], 3, [1.0; 3]);
        assert_eq!(particles.len(), 64);
        let rising: Vec<f64> = particles.particles.iter().map(|p| p.motion[1]).collect();
        particles.tick(&[], Some(&World::default()));
        // Gravity pulls every surviving particle down.
        for (particle, before) in particles.particles.iter().zip(rising) {
            assert!(particle.motion[1] < before);
        }
        for _ in 0..40 {
            particles.tick(&[], Some(&World::default()));
        }
        assert_eq!(particles.len(), 0);
    }

    #[test]
    fn the_particle_setting_filters_like_spawn_entity_fx() {
        let mut particles = Particles::default();
        assert!((0..100).all(|_| particles.allowed()));
        particles.setting = 2;
        assert!((0..100).all(|_| !particles.allowed()));
        particles.setting = 1;
        let kept = (0..3000).filter(|_| particles.allowed()).count();
        assert!((1800..2200).contains(&kept), "about two in three: {kept}");
    }
}
