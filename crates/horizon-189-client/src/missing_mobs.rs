//! Missing legacy mobs, from vanilla 1.8.9 Model* and Render* classes.
//! Constructor geometry is in parts; animation citations sit beside each port.
// Keep the literal float constants used by the legacy model bytecode.
#![allow(clippy::approx_constant)]
use super::*;
use horizon_physics_189::trig::{cos, sin};
#[path = "missing_mobs/parts.rs"]
mod parts;
use parts::*;
#[path = "missing_mobs/horse.rs"]
mod horse;
#[path = "missing_mobs/vehicles.rs"]
mod vehicles;

#[derive(Clone, Copy)]
struct Node {
    point: [f32; 3],
    angles: [f32; 3],
    cubes: &'static [Cuboid],
    children: &'static [Node],
}
impl Node {
    fn matrix(self, base: Mat4) -> Mat4 {
        part(base, self.point, self.angles) * Mat4::from_scale(Vec3::splat(16.0))
    }
    fn draw(self, out: &mut Vec<Vertex>, base: Mat4, texture: Texture) {
        let matrix = self.matrix(base);
        for &cube in self.cubes {
            add(
                out,
                matrix * Mat4::from_scale(Vec3::splat(1.0 / 16.0)),
                cube,
                texture,
                [1.0; 3],
            );
        }
        for &child in self.children {
            child.draw(out, matrix, texture);
        }
    }
    fn posed(mut self, angles: [f32; 3]) -> Self {
        self.angles = angles;
        self
    }
}
fn child(base: Mat4, small: bool) -> Mat4 {
    if small {
        base * Mat4::from_scale(Vec3::splat(0.5)) * Mat4::from_translation(Vec3::Y * 1.5)
    } else {
        base
    }
}
fn wave(t: f32, period: f32) -> f32 {
    ((t % period - period * 0.5).abs() - period * 0.25) / (period * 0.25)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    out: &mut Vec<Vertex>,
    id: i32,
    e: &Entity,
    p: f32,
    origin: [i64; 3],
    registry: Option<&crate::terrain::Registry>,
    bindings: Option<&crate::skins::Bindings>,
    glint: &mut Vec<Vertex>,
    millis: u64,
) {
    if matches!(e.kind, Kind::Object(1 | 10)) {
        vehicles::render(out, id, e, p, origin, registry);
        return;
    }
    let yaw = lerp_angle(e.previous_body_yaw, e.body_yaw, p);
    let head = [
        lerp(e.previous_pitch, e.pitch, p).to_radians(),
        (lerp_angle(e.previous_head_yaw, e.head_yaw, p) - yaw).to_radians(),
        0.0,
    ];
    let mut base = Mat4::from_translation(position(e, p, origin));
    if let Some(squid) = &e.squid {
        base = base
            * Mat4::from_translation(Vec3::Y * 0.5)
            * Mat4::from_rotation_y((180.0 - yaw).to_radians())
            * Mat4::from_rotation_x(lerp(squid.previous_pitch, squid.pitch, p).to_radians())
            * Mat4::from_rotation_y(lerp(squid.previous_yaw, squid.yaw, p).to_radians())
            * Mat4::from_translation(Vec3::Y * (-1.2));
    } else {
        base *= Mat4::from_rotation_y((180.0 - yaw).to_radians());
    }
    let limb = e.limb_swing - e.limb_amount * (1.0 - p);
    let amount = lerp(e.previous_limb_amount, e.limb_amount, p).min(1.0);
    // RenderIronGolem.rotateCorpse.
    if e.kind == Kind::Mob(99) && e.limb_amount >= 0.01 {
        base *= Mat4::from_rotation_z((6.5 * wave(limb + 6.0, 13.0)).to_radians());
    }
    if e.kind == Kind::Mob(98) && e.tame_flags & 4 != 0 {
        base *= Mat4::from_scale(Vec3::splat(0.8));
    }
    base = base
        * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0))
        * Mat4::from_translation(Vec3::new(0.0, -1.5078125, 0.0));
    match e.kind {
        Kind::Object(78) => stand(out, e, base, yaw, registry, bindings, glint, millis),
        Kind::Mob(61) => blaze(out, base, head, e.age as f32 + p),
        Kind::Mob(66) => witch(out, e, id, base, head, limb, amount),
        Kind::Mob(99) => golem(out, e, base, head, limb, amount, p, registry),
        Kind::Mob(97) => snowman(out, base, head, registry),
        Kind::Mob(96) => mooshroom(out, e, base, head, limb, amount, registry),
        Kind::Mob(100) => horse::render(out, e, base, head, limb, amount, p),
        Kind::Mob(98) => ocelot(out, e, base, head, limb, amount),
        Kind::Mob(101) => rabbit(out, e, base, head, p),
        Kind::Mob(94) => squid(out, e, base, p),
        _ => {}
    }
}

// ModelArmorStand/ModelArmorStandArmor.setRotationAngles; LayerBipedArmor,
// LayerHeldItem and LayerCustomHead. Invisible bodies still render their layers.
#[allow(clippy::too_many_arguments)]
fn stand(
    out: &mut Vec<Vertex>,
    e: &Entity,
    base: Mat4,
    yaw: f32,
    registry: Option<&crate::terrain::Registry>,
    bindings: Option<&crate::skins::Bindings>,
    glint: &mut Vec<Vertex>,
    millis: u64,
) {
    let pose = e
        .stand_pose
        .as_deref()
        .copied()
        .unwrap_or(horizon_world_189::entities::STAND_POSE)
        .map(|v| v.map(f32::to_radians));
    let small = e.stand_flags & 1 != 0;
    let body = child(base, small);
    let head = if small {
        base * Mat4::from_scale(Vec3::splat(0.75)) * Mat4::from_translation(Vec3::Y)
    } else {
        base
    };
    let mut wood_head = ARMOR_STAND_BIPED_HEAD.posed(pose[0]);
    wood_head.point[1] = 1.0;
    if !e.invisible() {
        wood_head.draw(out, head, Texture::ArmorStand);
        ARMOR_STAND_BIPED_BODY
            .posed(pose[1])
            .draw(out, body, Texture::ArmorStand);
        for node in [
            ARMOR_STAND_STAND_RIGHT_SIDE,
            ARMOR_STAND_STAND_LEFT_SIDE,
            ARMOR_STAND_STAND_WAIST,
        ] {
            node.posed(pose[1]).draw(out, body, Texture::ArmorStand);
        }
        if e.stand_flags & 4 != 0 {
            ARMOR_STAND_BIPED_LEFT_ARM
                .posed(pose[2])
                .draw(out, body, Texture::ArmorStand);
            ARMOR_STAND_BIPED_RIGHT_ARM
                .posed(pose[3])
                .draw(out, body, Texture::ArmorStand);
        }
        ARMOR_STAND_BIPED_LEFT_LEG
            .posed(pose[4])
            .draw(out, body, Texture::ArmorStand);
        ARMOR_STAND_BIPED_RIGHT_LEG
            .posed(pose[5])
            .draw(out, body, Texture::ArmorStand);
        if e.stand_flags & 8 == 0 {
            ARMOR_STAND_STAND_BASE
                .posed([0.0, -yaw.to_radians(), 0.0])
                .draw(out, body, Texture::ArmorStand);
        }
    }
    let mut helmet = ARMOR_STAND_ARMOR_BIPED_HEAD.posed(pose[0]);
    helmet.point[1] = 1.0;
    let mut left = ARMOR_STAND_ARMOR_BIPED_LEFT_LEG.posed(pose[4]);
    left.point[1] = 11.0;
    let mut right = ARMOR_STAND_ARMOR_BIPED_RIGHT_LEG.posed(pose[5]);
    right.point[1] = 11.0;
    let torso = ARMOR_STAND_ARMOR_BIPED_BODY.posed(pose[1]);
    let la = ARMOR_STAND_ARMOR_BIPED_LEFT_ARM.posed(pose[2]);
    let ra = ARMOR_STAND_ARMOR_BIPED_RIGHT_ARM.posed(pose[3]);
    for (slot, item) in e.equipment.iter().enumerate().skip(1) {
        let Some(item) = item else { continue };
        if let Some(texture) = armor_texture(item.id, slot) {
            let start = out.len();
            let pieces: &[(Node, Mat4)] = match slot {
                4 => &[(helmet, head)],
                3 => &[(torso, body), (la, body), (ra, body)],
                2 => &[(torso, body), (left, body), (right, body)],
                _ => &[(left, body), (right, body)],
            };
            for &(node, parent) in pieces {
                for &cube in node.cubes {
                    add(
                        out,
                        part(parent, node.point, node.angles),
                        cube.inflated(if slot == 2 { 0.5 } else { 1.0 }),
                        texture,
                        leather_colour(item),
                    );
                }
            }
            if has_glint(item)
                && let Some(layer) = registry.and_then(|r| r.sprite("enchanted_item_glint"))
            {
                armor_glint(glint, &out[start..], layer, millis as f32 / 50.0);
            }
        } else if slot == 4 {
            let head_root = if small {
                base * Mat4::from_scale(Vec3::splat(0.7)) * Mat4::from_translation(Vec3::Y)
            } else {
                base
            };
            let bone = helmet.matrix(head_root);
            if item.id == 397 {
                let layer = e.equipment_heads[1]
                    .as_ref()
                    .and_then(|o| bindings.and_then(|b| b.get(&o.uuid)))
                    .map(|b| b.skin);
                let texture = match item.damage {
                    1 => Texture::WitherSkeleton,
                    2 => Texture::Zombie,
                    3 => Texture::Steve,
                    4 => Texture::Creeper,
                    _ => Texture::Skeleton,
                };
                let m = bone * Mat4::from_scale(Vec3::splat(1.1875 / 16.0));
                add(
                    out,
                    m,
                    cuboid(0.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]),
                    layer.unwrap_or(texture as u32),
                    [1.0; 3],
                );
                if item.damage == 3 {
                    add(
                        out,
                        m,
                        cuboid(32.0, 0.0, [-4.0, -8.0, -4.0], [8, 8, 8]).inflated(0.25),
                        layer.unwrap_or(texture as u32),
                        [1.0; 3],
                    );
                }
            } else if let Some(registry) = registry {
                registry.held_block(
                    out,
                    item,
                    bone * Mat4::from_translation(Vec3::new(0.0, -0.25, 0.0))
                        * Mat4::from_rotation_y(PI)
                        * Mat4::from_scale(Vec3::new(0.625, -0.625, -0.625)),
                );
            }
        }
    }
    if let (Some(item), Some(registry)) = (&e.equipment[0], registry) {
        let held_base = if small {
            base * Mat4::from_translation(Vec3::Y * 0.625)
                * Mat4::from_rotation_x(20_f32.to_radians())
                * Mat4::from_scale(Vec3::splat(0.5))
        } else {
            base
        };
        let hand = ra.matrix(held_base)
            * Mat4::from_translation(Vec3::new(-1.0 / 16.0, 7.0 / 16.0, 1.0 / 16.0));
        crate::hand::third_person(out, hand, item, registry, false, None, false);
    }
}

// ModelBlaze.setRotationAngles: three independently revolving rings.
fn blaze(out: &mut Vec<Vertex>, base: Mat4, head: [f32; 3], age: f32) {
    add(
        out,
        part(base, [0.0; 3], head),
        cuboid(0.0, 0.0, [-4.0; 3], [8; 3]),
        Texture::Blaze,
        [1.0; 3],
    );
    for ring in 0..3 {
        let (mut a, r, y) = match ring {
            0 => (age * PI * (-0.1), 9.0, -2.0),
            1 => (0.7853982 + age * PI * 0.03, 7.0, 2.0),
            _ => (0.47123894 + age * PI * (-0.05), 5.0, 11.0),
        };
        for j in 0..4 {
            let i = (ring * 4 + j) as f32;
            let dy = if ring == 2 {
                cos((i * 1.5 + age) * 0.5)
            } else {
                cos((i * 2.0 + age) * 0.25)
            };
            add(
                out,
                part(base, [cos(a) * r, y + dy, sin(a) * r], [0.0; 3]),
                cuboid(0.0, 16.0, [0.0; 3], [2, 8, 2]),
                Texture::Blaze,
                [1.0; 3],
            );
            a += PI / 2.0;
        }
    }
}
fn witch(
    out: &mut Vec<Vertex>,
    e: &Entity,
    id: i32,
    base: Mat4,
    head: [f32; 3],
    limb: f32,
    amount: f32,
) {
    let mut h = WITCH_VILLAGER_HEAD.posed(head);
    h.children = &[];
    h.draw(out, base, Texture::Witch);
    let m = h.matrix(base);
    WITCH_WITCH_HAT.draw(out, m, Texture::Witch);
    let f = 0.01 * (id % 10) as f32;
    let mut nose = WITCH_VILLAGER_NOSE.posed([
        sin(e.age as f32 * f) * 4.5 * PI / 180.0,
        0.0,
        cos(e.age as f32 * f) * 2.5 * PI / 180.0,
    ]);
    let mut nm = m;
    if e.equipment[0].is_some() {
        nose.angles[0] = -0.9;
        nm *= Mat4::from_translation(Vec3::new(0.0, 0.1875, -0.09375));
    }
    nose.draw(out, nm, Texture::Witch);
    WITCH_VILLAGER_BODY.draw(out, base, Texture::Witch);
    let mut arms = WITCH_VILLAGER_ARMS.posed([-0.75, 0.0, 0.0]);
    arms.point = [0.0, 3.0, -1.0];
    arms.draw(out, base, Texture::Witch);
    for (node, phase) in [
        (WITCH_RIGHT_VILLAGER_LEG, 0.0),
        (WITCH_LEFT_VILLAGER_LEG, PI),
    ] {
        node.posed([cos(limb * 0.6662 + phase) * 1.4 * amount * 0.5, 0.0, 0.0])
            .draw(out, base, Texture::Witch);
    }
}
#[allow(clippy::too_many_arguments)]
fn golem(
    out: &mut Vec<Vertex>,
    e: &Entity,
    base: Mat4,
    head: [f32; 3],
    limb: f32,
    amount: f32,
    p: f32,
    registry: Option<&crate::terrain::Registry>,
) {
    IRON_GOLEM_IRON_GOLEM_HEAD
        .posed(head)
        .draw(out, base, Texture::IronGolem);
    IRON_GOLEM_IRON_GOLEM_BODY.draw(out, base, Texture::IronGolem);
    for (node, sign) in [
        (IRON_GOLEM_IRON_GOLEM_LEFT_LEG, -1.0),
        (IRON_GOLEM_IRON_GOLEM_RIGHT_LEG, 1.0),
    ] {
        node.posed([sign * 1.5 * wave(limb, 13.0) * amount, 0.0, 0.0])
            .draw(out, base, Texture::IronGolem);
    }
    let (r, l) = if e.golem_attack > 0 {
        let a = -2.0 + 1.5 * wave(f32::from(e.golem_attack) - p, 10.0);
        (a, a)
    } else if e.golem_flower > 0 {
        (-0.8 + 0.025 * wave(f32::from(e.golem_flower), 70.0), 0.0)
    } else {
        (
            (-0.2 + 1.5 * wave(limb, 13.0)) * amount,
            (-0.2 - 1.5 * wave(limb, 13.0)) * amount,
        )
    };
    IRON_GOLEM_IRON_GOLEM_RIGHT_ARM
        .posed([r, 0.0, 0.0])
        .draw(out, base, Texture::IronGolem);
    IRON_GOLEM_IRON_GOLEM_LEFT_ARM
        .posed([l, 0.0, 0.0])
        .draw(out, base, Texture::IronGolem);
    if e.golem_flower > 0
        && let Some(registry) = registry
    {
        let m = base
            * Mat4::from_rotation_x((5.0 + 180.0 * r / PI).to_radians())
            * Mat4::from_rotation_x(PI / 2.0)
            * Mat4::from_translation(Vec3::new(-0.9375, -0.625, -0.9375))
            * Mat4::from_scale(Vec3::new(0.5, -0.5, 0.5))
            * Mat4::from_translation(Vec3::splat(0.5));
        registry.block_model(out, horizon_world_189::BlockState(38 << 4), m, 1.0);
    }
}
fn snowman(
    out: &mut Vec<Vertex>,
    base: Mat4,
    head: [f32; 3],
    registry: Option<&crate::terrain::Registry>,
) {
    let h = SNOW_MAN_HEAD.posed(head);
    h.draw(out, base, Texture::Snowman);
    SNOW_MAN_BOTTOM_BODY.draw(out, base, Texture::Snowman);
    let yaw = head[1] * 0.25;
    SNOW_MAN_BODY
        .posed([0.0, yaw, 0.0])
        .draw(out, base, Texture::Snowman);
    for (mut node, sign, y, z) in [
        (SNOW_MAN_RIGHT_HAND, 1.0, yaw, 1.0),
        (SNOW_MAN_LEFT_HAND, -1.0, PI + yaw, -1.0),
    ] {
        node.point = [sign * cos(yaw) * 5.0, 6.0, -sign * sin(yaw) * 5.0];
        node.angles = [0.0, y, z];
        node.draw(out, base, Texture::Snowman);
    }
    if let Some(registry) = registry {
        registry.block_model(
            out,
            horizon_world_189::BlockState(86 << 4),
            h.matrix(base)
                * Mat4::from_translation(Vec3::new(0.0, -0.34375, 0.0))
                * Mat4::from_rotation_y(PI)
                * Mat4::from_scale(Vec3::new(0.625, -0.625, -0.625)),
            1.0,
        );
    }
}
fn mooshroom(
    out: &mut Vec<Vertex>,
    e: &Entity,
    base: Mat4,
    head: [f32; 3],
    limb: f32,
    amount: f32,
    registry: Option<&crate::terrain::Registry>,
) {
    let head_base = if e.child {
        base * Mat4::from_translation(Vec3::new(0.0, 0.5, 0.375))
    } else {
        base
    };
    let h = COW_HEAD.posed(head);
    h.draw(out, head_base, Texture::Mooshroom);
    let body = child(base, e.child);
    COW_BODY
        .posed([PI / 2.0, 0.0, 0.0])
        .draw(out, body, Texture::Mooshroom);
    for (node, phase) in [
        (COW_LEG1, 0.0),
        (COW_LEG2, PI),
        (COW_LEG3, PI),
        (COW_LEG4, 0.0),
    ] {
        node.posed([cos(limb * 0.6662 + phase) * 1.4 * amount, 0.0, 0.0])
            .draw(out, body, Texture::Mooshroom);
    }
    if !e.child
        && let Some(registry) = registry
    {
        let m = base
            * Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0))
            * Mat4::from_translation(Vec3::new(0.2, 0.35, 0.5))
            * Mat4::from_rotation_y(42_f32.to_radians());
        // block_model is centered; vanilla's final (-.5,-.5,.5) becomes (0,0,1).
        for m in [
            m * Mat4::from_translation(Vec3::Z),
            m * Mat4::from_translation(Vec3::new(0.1, 0.0, -0.6))
                * Mat4::from_rotation_y(42_f32.to_radians())
                * Mat4::from_translation(Vec3::Z),
            h.matrix(base)
                * Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0))
                * Mat4::from_translation(Vec3::new(0.0, 0.7, -0.2))
                * Mat4::from_rotation_y(12_f32.to_radians())
                * Mat4::from_translation(Vec3::Z),
        ] {
            registry.block_model(out, horizon_world_189::BlockState(40 << 4), m, 1.0);
        }
    }
}
fn squid(out: &mut Vec<Vertex>, e: &Entity, base: Mat4, p: f32) {
    let angle = |phase: f32, water: bool| {
        if water {
            if phase < PI {
                horizon_physics_189::trig::sin((phase / PI).powi(2) * PI) * PI * 0.25
            } else {
                0.0
            }
        } else {
            horizon_physics_189::trig::sin(phase).abs() * PI * 0.25
        }
    };
    let tilt = e.squid.as_ref().map_or(0.0, |s| {
        lerp(
            angle(s.previous_phase, s.previous_water),
            angle(s.phase, s.water),
            p,
        )
    });
    SQUID_SQUID_BODY.draw(out, base, Texture::Squid);
    for &node in SQUID_SQUID_TENTACLES {
        node.posed([tilt, node.angles[1], 0.0])
            .draw(out, base, Texture::Squid);
    }
}

// ModelOcelot.setLivingAnimations/setRotationAngles, including crouch/run/sit.
fn ocelot(out: &mut Vec<Vertex>, e: &Entity, base: Mat4, head: [f32; 3], limb: f32, amount: f32) {
    let texture = match e.variant {
        1 => Texture::CatBlack,
        2 => Texture::CatRed,
        3 => Texture::CatSiamese,
        _ => Texture::Ocelot,
    };
    let mut h = OCELOT_OCELOT_HEAD.posed(head);
    let mut body = OCELOT_OCELOT_BODY.posed([PI / 2.0, 0.0, 0.0]);
    let mut tail = OCELOT_OCELOT_TAIL;
    let mut tail2 = OCELOT_OCELOT_TAIL2;
    let mut legs = [
        OCELOT_OCELOT_BACK_LEFT_LEG,
        OCELOT_OCELOT_BACK_RIGHT_LEG,
        OCELOT_OCELOT_FRONT_LEFT_LEG,
        OCELOT_OCELOT_FRONT_RIGHT_LEG,
    ];
    let crouch = e.sneaking();
    let sprint = e.flags & 8 != 0;
    let sit = !crouch && !sprint && e.tame_flags & 1 != 0;
    if crouch {
        body.point[1] += 1.0;
        h.point[1] += 2.0;
        tail.point[1] += 1.0;
        tail2.point[1] -= 4.0;
        tail2.point[2] += 2.0;
        tail.angles[0] = PI / 2.0;
    } else if sprint {
        tail2.point[1] = tail.point[1];
        tail2.point[2] += 2.0;
        tail.angles[0] = PI / 2.0;
    } else if sit {
        body.angles[0] = PI / 4.0;
        body.point[1] -= 4.0;
        body.point[2] += 5.0;
        h.point[1] -= 3.3;
        h.point[2] += 1.0;
        tail.point[1] += 8.0;
        tail.point[2] -= 2.0;
        tail2.point[1] += 2.0;
        tail2.point[2] -= 0.8;
        tail.angles[0] = 1.7278761;
        tail2.angles[0] = 2.670354;
        for leg in &mut legs[..2] {
            leg.angles[0] = -PI / 2.0;
            leg.point[1] = 21.0;
            leg.point[2] = 1.0;
        }
        for leg in &mut legs[2..] {
            leg.angles[0] = -0.15707964;
            leg.point[1] = 15.8;
            leg.point[2] = -7.0;
        }
    }
    if !sit {
        let phases = if sprint {
            [0.0, 0.3, PI + 0.3, PI]
        } else {
            [0.0, PI, PI, 0.0]
        };
        for (leg, phase) in legs.iter_mut().zip(phases) {
            leg.angles[0] = horizon_physics_189::trig::cos(limb * 0.6662 + phase) * amount;
        }
        tail2.angles[0] = 1.7278761
            + if sprint {
                0.31415927
            } else if crouch {
                0.47123894
            } else {
                PI / 4.0
            } * horizon_physics_189::trig::cos(limb)
                * amount;
    }
    let head_base = if e.child {
        base * Mat4::from_scale(Vec3::splat(0.75))
            * Mat4::from_translation(Vec3::new(0.0, 10.0 / 16.0, 4.0 / 16.0))
    } else {
        base
    };
    h.draw(out, head_base, texture);
    let body_base = child(base, e.child);
    for node in [body, tail, tail2].into_iter().chain(legs) {
        node.draw(out, body_base, texture);
    }
}
// ModelRabbit.setRotationAngles/render; EntityRabbit status 1 starts ten ticks.
fn rabbit(out: &mut Vec<Vertex>, e: &Entity, base: Mat4, head: [f32; 3], p: f32) {
    let toast = e.custom_name.as_deref().is_some_and(|name| {
        let mut skip = false;
        name.chars()
            .filter(|c| {
                if skip {
                    skip = false;
                    false
                } else if *c == '§' {
                    skip = true;
                    false
                } else {
                    true
                }
            })
            .eq("Toast".chars())
    });
    let texture = if toast {
        Texture::RabbitToast
    } else {
        match e.variant {
            1 => Texture::RabbitWhite,
            2 => Texture::RabbitBlack,
            3 => Texture::RabbitSplotched,
            4 => Texture::RabbitGold,
            5 => Texture::RabbitSalt,
            99 => Texture::RabbitKiller,
            _ => Texture::RabbitBrown,
        }
    };
    let jump = e.rabbit_jump.map_or(0.0, |t| {
        horizon_physics_189::trig::sin((f32::from(t) + p) / 10.0 * PI)
    });
    let body = child(base, e.child);
    let head_base = if e.child {
        base * Mat4::from_translation(Vec3::new(0.0, 5.0 / 16.0, 2.0 / 16.0))
    } else {
        base
    };
    RABBIT_RABBIT_HEAD.posed(head).draw(out, head_base, texture);
    RABBIT_RABBIT_NOSE.posed(head).draw(out, head_base, texture);
    RABBIT_RABBIT_LEFT_EAR
        .posed([head[0], head[1] + 0.2617994, 0.0])
        .draw(out, head_base, texture);
    RABBIT_RABBIT_RIGHT_EAR
        .posed([head[0], head[1] - 0.2617994, 0.0])
        .draw(out, head_base, texture);
    RABBIT_RABBIT_BODY.draw(out, body, texture);
    RABBIT_RABBIT_TAIL.draw(out, body, texture);
    for node in [RABBIT_RABBIT_LEFT_FOOT, RABBIT_RABBIT_RIGHT_FOOT] {
        node.posed([(jump * 50.0).to_radians(), 0.0, 0.0])
            .draw(out, body, texture);
    }
    for node in [RABBIT_RABBIT_LEFT_THIGH, RABBIT_RABBIT_RIGHT_THIGH] {
        node.posed([(jump * 50.0 - 21.0).to_radians(), 0.0, 0.0])
            .draw(out, body, texture);
    }
    for node in [RABBIT_RABBIT_LEFT_ARM, RABBIT_RABBIT_RIGHT_ARM] {
        node.posed([(jump * (-40.0) - 11.0).to_radians(), 0.0, 0.0])
            .draw(out, body, texture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(actual: f32, expected: &serde_json::Value) {
        assert!(
            (f64::from(actual) - expected.as_f64().unwrap()).abs() < 0.00001,
            "{actual} != {expected}"
        );
    }
    fn compare(node: Node, reference: &serde_json::Value) {
        for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
            near(node.point[i], &reference[format!("rotationPoint{axis}")]);
            near(node.angles[i], &reference[format!("rotateAngle{axis}")]);
        }
        let cubes = reference["boxes"].as_array().unwrap();
        assert_eq!(node.cubes.len(), cubes.len());
        for (cube, r) in node.cubes.iter().zip(cubes) {
            near(cube.u, &r["u"]);
            near(cube.v, &r["v"]);
            near(cube.inflate, &r["inflate"]);
            assert_eq!(cube.mirror, r["mirror"].as_bool().unwrap());
            for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                near(cube.origin[i], &r[format!("pos{axis}1")]);
                let size = r[format!("pos{axis}2")].as_f64().unwrap()
                    - r[format!("pos{axis}1")].as_f64().unwrap();
                assert!((f64::from(cube.size[i]) - size).abs() < 0.00001);
            }
        }
        let children = reference["children"].as_array().unwrap();
        assert_eq!(node.children.len(), children.len());
        for (&child, r) in node.children.iter().zip(children) {
            compare(child, r);
        }
    }
    #[test]
    #[ignore = "run tools/test_189_mob_models.py with the owned runtime"]
    fn owned_model_constructors() {
        let Some(path) = std::env::var_os("BOB_MOB_REFERENCE") else {
            eprintln!("MOB_ORACLE_SKIPPED: run tools/test_189_mob_models.py");
            return;
        };
        let reference: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        for (&node, r) in BOAT_BOAT_SIDES
            .iter()
            .zip(reference["ModelBoat"]["boatSides"].as_array().unwrap())
        {
            compare(node, r);
        }
        for (&node, r) in MINECART_SIDE_MODELS
            .iter()
            .zip(reference["ModelMinecart"]["sideModels"].as_array().unwrap())
        {
            compare(node, r);
        }
        assert_eq!(
            serde_json::to_value(horizon_world_189::entities::vehicle::RAILS).unwrap(),
            reference["MinecartRails"]
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_HEAD,
            &reference["ModelArmorStandArmor"]["bipedHead"],
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_BODY,
            &reference["ModelArmorStandArmor"]["bipedBody"],
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_RIGHT_ARM,
            &reference["ModelArmorStandArmor"]["bipedRightArm"],
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_LEFT_ARM,
            &reference["ModelArmorStandArmor"]["bipedLeftArm"],
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_RIGHT_LEG,
            &reference["ModelArmorStandArmor"]["bipedRightLeg"],
        );
        compare(
            ARMOR_STAND_ARMOR_BIPED_LEFT_LEG,
            &reference["ModelArmorStandArmor"]["bipedLeftLeg"],
        );
        compare(
            ARMOR_STAND_STAND_RIGHT_SIDE,
            &reference["ModelArmorStand"]["standRightSide"],
        );
        compare(
            ARMOR_STAND_STAND_LEFT_SIDE,
            &reference["ModelArmorStand"]["standLeftSide"],
        );
        compare(
            ARMOR_STAND_STAND_WAIST,
            &reference["ModelArmorStand"]["standWaist"],
        );
        compare(
            ARMOR_STAND_STAND_BASE,
            &reference["ModelArmorStand"]["standBase"],
        );
        compare(
            ARMOR_STAND_BIPED_HEAD,
            &reference["ModelArmorStand"]["bipedHead"],
        );
        compare(
            ARMOR_STAND_BIPED_BODY,
            &reference["ModelArmorStand"]["bipedBody"],
        );
        compare(
            ARMOR_STAND_BIPED_RIGHT_ARM,
            &reference["ModelArmorStand"]["bipedRightArm"],
        );
        compare(
            ARMOR_STAND_BIPED_LEFT_ARM,
            &reference["ModelArmorStand"]["bipedLeftArm"],
        );
        compare(
            ARMOR_STAND_BIPED_RIGHT_LEG,
            &reference["ModelArmorStand"]["bipedRightLeg"],
        );
        compare(
            ARMOR_STAND_BIPED_LEFT_LEG,
            &reference["ModelArmorStand"]["bipedLeftLeg"],
        );
        compare(COW_HEAD, &reference["ModelCow"]["head"]);
        compare(COW_BODY, &reference["ModelCow"]["body"]);
        compare(COW_LEG1, &reference["ModelCow"]["leg1"]);
        compare(COW_LEG2, &reference["ModelCow"]["leg2"]);
        compare(COW_LEG3, &reference["ModelCow"]["leg3"]);
        compare(COW_LEG4, &reference["ModelCow"]["leg4"]);
        compare(HORSE_HEAD, &reference["ModelHorse"]["head"]);
        compare(
            HORSE_FIELD_178711_B,
            &reference["ModelHorse"]["field_178711_b"],
        );
        compare(
            HORSE_FIELD_178712_C,
            &reference["ModelHorse"]["field_178712_c"],
        );
        compare(
            HORSE_HORSE_LEFT_EAR,
            &reference["ModelHorse"]["horseLeftEar"],
        );
        compare(
            HORSE_HORSE_RIGHT_EAR,
            &reference["ModelHorse"]["horseRightEar"],
        );
        compare(HORSE_MULE_LEFT_EAR, &reference["ModelHorse"]["muleLeftEar"]);
        compare(
            HORSE_MULE_RIGHT_EAR,
            &reference["ModelHorse"]["muleRightEar"],
        );
        compare(HORSE_NECK, &reference["ModelHorse"]["neck"]);
        compare(
            HORSE_HORSE_FACE_ROPES,
            &reference["ModelHorse"]["horseFaceRopes"],
        );
        compare(HORSE_MANE, &reference["ModelHorse"]["mane"]);
        compare(HORSE_BODY, &reference["ModelHorse"]["body"]);
        compare(HORSE_TAIL_BASE, &reference["ModelHorse"]["tailBase"]);
        compare(HORSE_TAIL_MIDDLE, &reference["ModelHorse"]["tailMiddle"]);
        compare(HORSE_TAIL_TIP, &reference["ModelHorse"]["tailTip"]);
        compare(HORSE_BACK_LEFT_LEG, &reference["ModelHorse"]["backLeftLeg"]);
        compare(
            HORSE_BACK_LEFT_SHIN,
            &reference["ModelHorse"]["backLeftShin"],
        );
        compare(
            HORSE_BACK_LEFT_HOOF,
            &reference["ModelHorse"]["backLeftHoof"],
        );
        compare(
            HORSE_BACK_RIGHT_LEG,
            &reference["ModelHorse"]["backRightLeg"],
        );
        compare(
            HORSE_BACK_RIGHT_SHIN,
            &reference["ModelHorse"]["backRightShin"],
        );
        compare(
            HORSE_BACK_RIGHT_HOOF,
            &reference["ModelHorse"]["backRightHoof"],
        );
        compare(
            HORSE_FRONT_LEFT_LEG,
            &reference["ModelHorse"]["frontLeftLeg"],
        );
        compare(
            HORSE_FRONT_LEFT_SHIN,
            &reference["ModelHorse"]["frontLeftShin"],
        );
        compare(
            HORSE_FRONT_LEFT_HOOF,
            &reference["ModelHorse"]["frontLeftHoof"],
        );
        compare(
            HORSE_FRONT_RIGHT_LEG,
            &reference["ModelHorse"]["frontRightLeg"],
        );
        compare(
            HORSE_FRONT_RIGHT_SHIN,
            &reference["ModelHorse"]["frontRightShin"],
        );
        compare(
            HORSE_FRONT_RIGHT_HOOF,
            &reference["ModelHorse"]["frontRightHoof"],
        );
        compare(
            HORSE_MULE_LEFT_CHEST,
            &reference["ModelHorse"]["muleLeftChest"],
        );
        compare(
            HORSE_MULE_RIGHT_CHEST,
            &reference["ModelHorse"]["muleRightChest"],
        );
        compare(
            HORSE_HORSE_SADDLE_BOTTOM,
            &reference["ModelHorse"]["horseSaddleBottom"],
        );
        compare(
            HORSE_HORSE_SADDLE_FRONT,
            &reference["ModelHorse"]["horseSaddleFront"],
        );
        compare(
            HORSE_HORSE_SADDLE_BACK,
            &reference["ModelHorse"]["horseSaddleBack"],
        );
        compare(
            HORSE_HORSE_LEFT_SADDLE_ROPE,
            &reference["ModelHorse"]["horseLeftSaddleRope"],
        );
        compare(
            HORSE_HORSE_LEFT_SADDLE_METAL,
            &reference["ModelHorse"]["horseLeftSaddleMetal"],
        );
        compare(
            HORSE_HORSE_RIGHT_SADDLE_ROPE,
            &reference["ModelHorse"]["horseRightSaddleRope"],
        );
        compare(
            HORSE_HORSE_RIGHT_SADDLE_METAL,
            &reference["ModelHorse"]["horseRightSaddleMetal"],
        );
        compare(
            HORSE_HORSE_LEFT_FACE_METAL,
            &reference["ModelHorse"]["horseLeftFaceMetal"],
        );
        compare(
            HORSE_HORSE_RIGHT_FACE_METAL,
            &reference["ModelHorse"]["horseRightFaceMetal"],
        );
        compare(
            HORSE_HORSE_LEFT_REIN,
            &reference["ModelHorse"]["horseLeftRein"],
        );
        compare(
            HORSE_HORSE_RIGHT_REIN,
            &reference["ModelHorse"]["horseRightRein"],
        );
        compare(
            OCELOT_OCELOT_BACK_LEFT_LEG,
            &reference["ModelOcelot"]["ocelotBackLeftLeg"],
        );
        compare(
            OCELOT_OCELOT_BACK_RIGHT_LEG,
            &reference["ModelOcelot"]["ocelotBackRightLeg"],
        );
        compare(
            OCELOT_OCELOT_FRONT_LEFT_LEG,
            &reference["ModelOcelot"]["ocelotFrontLeftLeg"],
        );
        compare(
            OCELOT_OCELOT_FRONT_RIGHT_LEG,
            &reference["ModelOcelot"]["ocelotFrontRightLeg"],
        );
        compare(OCELOT_OCELOT_TAIL, &reference["ModelOcelot"]["ocelotTail"]);
        compare(
            OCELOT_OCELOT_TAIL2,
            &reference["ModelOcelot"]["ocelotTail2"],
        );
        compare(OCELOT_OCELOT_HEAD, &reference["ModelOcelot"]["ocelotHead"]);
        compare(OCELOT_OCELOT_BODY, &reference["ModelOcelot"]["ocelotBody"]);
        compare(
            RABBIT_RABBIT_LEFT_FOOT,
            &reference["ModelRabbit"]["rabbitLeftFoot"],
        );
        compare(
            RABBIT_RABBIT_RIGHT_FOOT,
            &reference["ModelRabbit"]["rabbitRightFoot"],
        );
        compare(
            RABBIT_RABBIT_LEFT_THIGH,
            &reference["ModelRabbit"]["rabbitLeftThigh"],
        );
        compare(
            RABBIT_RABBIT_RIGHT_THIGH,
            &reference["ModelRabbit"]["rabbitRightThigh"],
        );
        compare(RABBIT_RABBIT_BODY, &reference["ModelRabbit"]["rabbitBody"]);
        compare(
            RABBIT_RABBIT_LEFT_ARM,
            &reference["ModelRabbit"]["rabbitLeftArm"],
        );
        compare(
            RABBIT_RABBIT_RIGHT_ARM,
            &reference["ModelRabbit"]["rabbitRightArm"],
        );
        compare(RABBIT_RABBIT_HEAD, &reference["ModelRabbit"]["rabbitHead"]);
        compare(
            RABBIT_RABBIT_RIGHT_EAR,
            &reference["ModelRabbit"]["rabbitRightEar"],
        );
        compare(
            RABBIT_RABBIT_LEFT_EAR,
            &reference["ModelRabbit"]["rabbitLeftEar"],
        );
        compare(RABBIT_RABBIT_TAIL, &reference["ModelRabbit"]["rabbitTail"]);
        compare(RABBIT_RABBIT_NOSE, &reference["ModelRabbit"]["rabbitNose"]);
        compare(SNOW_MAN_BODY, &reference["ModelSnowMan"]["body"]);
        compare(
            SNOW_MAN_BOTTOM_BODY,
            &reference["ModelSnowMan"]["bottomBody"],
        );
        compare(SNOW_MAN_HEAD, &reference["ModelSnowMan"]["head"]);
        compare(SNOW_MAN_RIGHT_HAND, &reference["ModelSnowMan"]["rightHand"]);
        compare(SNOW_MAN_LEFT_HAND, &reference["ModelSnowMan"]["leftHand"]);
        compare(SQUID_SQUID_BODY, &reference["ModelSquid"]["squidBody"]);
        for (i, &node) in SQUID_SQUID_TENTACLES.iter().enumerate() {
            compare(node, &reference["ModelSquid"]["squidTentacles"][i]);
        }
        compare(
            IRON_GOLEM_IRON_GOLEM_HEAD,
            &reference["ModelIronGolem"]["ironGolemHead"],
        );
        compare(
            IRON_GOLEM_IRON_GOLEM_BODY,
            &reference["ModelIronGolem"]["ironGolemBody"],
        );
        compare(
            IRON_GOLEM_IRON_GOLEM_RIGHT_ARM,
            &reference["ModelIronGolem"]["ironGolemRightArm"],
        );
        compare(
            IRON_GOLEM_IRON_GOLEM_LEFT_ARM,
            &reference["ModelIronGolem"]["ironGolemLeftArm"],
        );
        compare(
            IRON_GOLEM_IRON_GOLEM_LEFT_LEG,
            &reference["ModelIronGolem"]["ironGolemLeftLeg"],
        );
        compare(
            IRON_GOLEM_IRON_GOLEM_RIGHT_LEG,
            &reference["ModelIronGolem"]["ironGolemRightLeg"],
        );
        compare(WITCH_WITCH_HAT, &reference["ModelWitch"]["witchHat"]);
        compare(
            WITCH_VILLAGER_HEAD,
            &reference["ModelWitch"]["villagerHead"],
        );
        compare(
            WITCH_VILLAGER_BODY,
            &reference["ModelWitch"]["villagerBody"],
        );
        compare(
            WITCH_VILLAGER_ARMS,
            &reference["ModelWitch"]["villagerArms"],
        );
        compare(
            WITCH_RIGHT_VILLAGER_LEG,
            &reference["ModelWitch"]["rightVillagerLeg"],
        );
        compare(
            WITCH_LEFT_VILLAGER_LEG,
            &reference["ModelWitch"]["leftVillagerLeg"],
        );
        compare(
            WITCH_VILLAGER_NOSE,
            &reference["ModelWitch"]["villagerNose"],
        );
    }
}
