//! ModelHorse.setLivingAnimations and render (vanilla 1.8.9).
use super::*;
use horizon_physics_189::trig::{cos, sin};
fn max(a: f32, b: f32) -> f32 {
    a.max(b)
}
struct Horse {
    head: Node,
    field_178711_b: Node,
    field_178712_c: Node,
    horse_left_ear: Node,
    horse_right_ear: Node,
    mule_left_ear: Node,
    mule_right_ear: Node,
    neck: Node,
    horse_face_ropes: Node,
    mane: Node,
    body: Node,
    tail_base: Node,
    tail_middle: Node,
    tail_tip: Node,
    back_left_leg: Node,
    back_left_shin: Node,
    back_left_hoof: Node,
    back_right_leg: Node,
    back_right_shin: Node,
    back_right_hoof: Node,
    front_left_leg: Node,
    front_left_shin: Node,
    front_left_hoof: Node,
    front_right_leg: Node,
    front_right_shin: Node,
    front_right_hoof: Node,
    mule_left_chest: Node,
    mule_right_chest: Node,
    horse_saddle_bottom: Node,
    horse_saddle_front: Node,
    horse_saddle_back: Node,
    horse_left_saddle_rope: Node,
    horse_left_saddle_metal: Node,
    horse_right_saddle_rope: Node,
    horse_right_saddle_metal: Node,
    horse_left_face_metal: Node,
    horse_right_face_metal: Node,
    horse_left_rein: Node,
    horse_right_rein: Node,
}
impl Horse {
    fn new() -> Self {
        Self {
            head: HORSE_HEAD,
            field_178711_b: HORSE_FIELD_178711_B,
            field_178712_c: HORSE_FIELD_178712_C,
            horse_left_ear: HORSE_HORSE_LEFT_EAR,
            horse_right_ear: HORSE_HORSE_RIGHT_EAR,
            mule_left_ear: HORSE_MULE_LEFT_EAR,
            mule_right_ear: HORSE_MULE_RIGHT_EAR,
            neck: HORSE_NECK,
            horse_face_ropes: HORSE_HORSE_FACE_ROPES,
            mane: HORSE_MANE,
            body: HORSE_BODY,
            tail_base: HORSE_TAIL_BASE,
            tail_middle: HORSE_TAIL_MIDDLE,
            tail_tip: HORSE_TAIL_TIP,
            back_left_leg: HORSE_BACK_LEFT_LEG,
            back_left_shin: HORSE_BACK_LEFT_SHIN,
            back_left_hoof: HORSE_BACK_LEFT_HOOF,
            back_right_leg: HORSE_BACK_RIGHT_LEG,
            back_right_shin: HORSE_BACK_RIGHT_SHIN,
            back_right_hoof: HORSE_BACK_RIGHT_HOOF,
            front_left_leg: HORSE_FRONT_LEFT_LEG,
            front_left_shin: HORSE_FRONT_LEFT_SHIN,
            front_left_hoof: HORSE_FRONT_LEFT_HOOF,
            front_right_leg: HORSE_FRONT_RIGHT_LEG,
            front_right_shin: HORSE_FRONT_RIGHT_SHIN,
            front_right_hoof: HORSE_FRONT_RIGHT_HOOF,
            mule_left_chest: HORSE_MULE_LEFT_CHEST,
            mule_right_chest: HORSE_MULE_RIGHT_CHEST,
            horse_saddle_bottom: HORSE_HORSE_SADDLE_BOTTOM,
            horse_saddle_front: HORSE_HORSE_SADDLE_FRONT,
            horse_saddle_back: HORSE_HORSE_SADDLE_BACK,
            horse_left_saddle_rope: HORSE_HORSE_LEFT_SADDLE_ROPE,
            horse_left_saddle_metal: HORSE_HORSE_LEFT_SADDLE_METAL,
            horse_right_saddle_rope: HORSE_HORSE_RIGHT_SADDLE_ROPE,
            horse_right_saddle_metal: HORSE_HORSE_RIGHT_SADDLE_METAL,
            horse_left_face_metal: HORSE_HORSE_LEFT_FACE_METAL,
            horse_right_face_metal: HORSE_HORSE_RIGHT_FACE_METAL,
            horse_left_rein: HORSE_HORSE_LEFT_REIN,
            horse_right_rein: HORSE_HORSE_RIGHT_REIN,
        }
    }
}

pub(super) fn render(
    out: &mut Vec<Vertex>,
    e: &Entity,
    base: Mat4,
    head: [f32; 3],
    f: f32,
    g: f32,
    h: f32,
) {
    let Some(state) = &e.horse else { return };
    let mut model = Horse::new();
    let l = head[1].to_degrees().clamp(-20.0, 20.0);
    let mut m = head[0];
    if g > 0.2 {
        m += cos(f * 0.4) * 0.15 * g;
    }
    let n = lerp(state.previous[0], state.amount[0], h);
    let o = lerp(state.previous[1], state.amount[1], h);
    let p = 1.0 - o;
    let q = lerp(state.previous[2], state.amount[2], h);
    let saddled = state.flags & 4 != 0;
    let ridden = state.ridden;
    let r = e.age as f32 + h;
    let s = cos(f * 0.6662 + PI);
    let t = s * 0.8 * g;
    model.head.point[1] = 4.0;
    model.head.point[2] = -10.0;
    model.tail_base.point[1] = 3.0;
    model.tail_middle.point[2] = 14.0;
    model.mule_right_chest.point[1] = 3.0;
    model.mule_right_chest.point[2] = 10.0;
    model.body.angles[0] = 0.0;
    model.head.angles[0] = 0.5235988 + m;
    model.head.angles[1] = l / 57.295776;
    model.head.angles[0] =
        o * (0.2617994 + m) + n * 2.18166 + (1.0 - max(o, n)) * model.head.angles[0];
    model.head.angles[1] = o * l / 57.295776 + (1.0 - max(o, n)) * model.head.angles[1];
    model.head.point[1] = o * -6.0 + n * 11.0 + (1.0 - max(o, n)) * model.head.point[1];
    model.head.point[2] = -o + n * -10.0 + (1.0 - max(o, n)) * model.head.point[2];
    model.tail_base.point[1] = o * 9.0 + p * model.tail_base.point[1];
    model.tail_middle.point[2] = o * 18.0 + p * model.tail_middle.point[2];
    model.mule_right_chest.point[1] = o * 5.5 + p * model.mule_right_chest.point[1];
    model.mule_right_chest.point[2] = o * 15.0 + p * model.mule_right_chest.point[2];
    model.body.angles[0] = o * -45.0 / 57.295776 + p * model.body.angles[0];
    model.horse_left_ear.point[1] = model.head.point[1];
    model.horse_right_ear.point[1] = model.head.point[1];
    model.mule_left_ear.point[1] = model.head.point[1];
    model.mule_right_ear.point[1] = model.head.point[1];
    model.neck.point[1] = model.head.point[1];
    model.field_178711_b.point[1] = 0.02;
    model.field_178712_c.point[1] = 0.0;
    model.mane.point[1] = model.head.point[1];
    model.horse_left_ear.point[2] = model.head.point[2];
    model.horse_right_ear.point[2] = model.head.point[2];
    model.mule_left_ear.point[2] = model.head.point[2];
    model.mule_right_ear.point[2] = model.head.point[2];
    model.neck.point[2] = model.head.point[2];
    model.field_178711_b.point[2] = 0.02 - q * 1.0;
    model.field_178712_c.point[2] = 0.0 + q * 1.0;
    model.mane.point[2] = model.head.point[2];
    model.horse_left_ear.angles[0] = model.head.angles[0];
    model.horse_right_ear.angles[0] = model.head.angles[0];
    model.mule_left_ear.angles[0] = model.head.angles[0];
    model.mule_right_ear.angles[0] = model.head.angles[0];
    model.neck.angles[0] = model.head.angles[0];
    model.field_178711_b.angles[0] = 0.0 - 0.09424778 * q;
    model.field_178712_c.angles[0] = 0.0 + 0.15707964 * q;
    model.mane.angles[0] = model.head.angles[0];
    model.horse_left_ear.angles[1] = model.head.angles[1];
    model.horse_right_ear.angles[1] = model.head.angles[1];
    model.mule_left_ear.angles[1] = model.head.angles[1];
    model.mule_right_ear.angles[1] = model.head.angles[1];
    model.neck.angles[1] = model.head.angles[1];
    model.field_178711_b.angles[1] = 0.0;
    model.field_178712_c.angles[1] = 0.0;
    model.mane.angles[1] = model.head.angles[1];
    model.mule_left_chest.angles[0] = t / 5.0;
    model.mule_right_chest.angles[0] = -t / 5.0;
    let x: f32 = 0.2617994 * o;
    let y: f32 = cos(r * 0.6 + PI);
    model.front_left_leg.point[1] = -2.0 * o + 9.0 * p;
    model.front_left_leg.point[2] = -2.0 * o + -8.0 * p;
    model.front_right_leg.point[1] = model.front_left_leg.point[1];
    model.front_right_leg.point[2] = model.front_left_leg.point[2];
    model.back_left_shin.point[1] =
        model.back_left_leg.point[1] + sin(1.5707964 + x + p * -s * 0.5 * g) * 7.0;
    model.back_left_shin.point[2] =
        model.back_left_leg.point[2] + cos(4.712389 + x + p * -s * 0.5 * g) * 7.0;
    model.back_right_shin.point[1] =
        model.back_right_leg.point[1] + sin(1.5707964 + x + p * s * 0.5 * g) * 7.0;
    model.back_right_shin.point[2] =
        model.back_right_leg.point[2] + cos(4.712389 + x + p * s * 0.5 * g) * 7.0;
    let z: f32 = (-1.0471976 + y) * o + t * p;
    let aa: f32 = (-1.0471976 + -y) * o + -t * p;
    model.front_left_shin.point[1] = model.front_left_leg.point[1] + sin(1.5707964 + z) * 7.0;
    model.front_left_shin.point[2] = model.front_left_leg.point[2] + cos(4.712389 + z) * 7.0;
    model.front_right_shin.point[1] = model.front_right_leg.point[1] + sin(1.5707964 + aa) * 7.0;
    model.front_right_shin.point[2] = model.front_right_leg.point[2] + cos(4.712389 + aa) * 7.0;
    model.back_left_leg.angles[0] = x + -s * 0.5 * g * p;
    model.back_left_shin.angles[0] = -0.08726646 * o + (-s * 0.5 * g - max(0.0, s * 0.5 * g)) * p;
    model.back_left_hoof.angles[0] = -0.08726646 * o + (-s * 0.5 * g - max(0.0, s * 0.5 * g)) * p;
    model.back_right_leg.angles[0] = x + s * 0.5 * g * p;
    model.back_right_shin.angles[0] = -0.08726646 * o + (s * 0.5 * g - max(0.0, -s * 0.5 * g)) * p;
    model.back_right_hoof.angles[0] = -0.08726646 * o + (s * 0.5 * g - max(0.0, -s * 0.5 * g)) * p;
    model.front_left_leg.angles[0] = z;
    model.front_left_shin.angles[0] =
        (model.front_left_leg.angles[0] + PI * max(0.0, 0.2 + y * 0.2)) * o
            + (t + max(0.0, s * 0.5 * g)) * p;
    model.front_left_hoof.angles[0] =
        (model.front_left_leg.angles[0] + PI * max(0.0, 0.2 + y * 0.2)) * o
            + (t + max(0.0, s * 0.5 * g)) * p;
    model.front_right_leg.angles[0] = aa;
    model.front_right_shin.angles[0] =
        (model.front_right_leg.angles[0] + PI * max(0.0, 0.2 - y * 0.2)) * o
            + (-t + max(0.0, -s * 0.5 * g)) * p;
    model.front_right_hoof.angles[0] =
        (model.front_right_leg.angles[0] + PI * max(0.0, 0.2 - y * 0.2)) * o
            + (-t + max(0.0, -s * 0.5 * g)) * p;
    model.back_left_hoof.point[1] = model.back_left_shin.point[1];
    model.back_left_hoof.point[2] = model.back_left_shin.point[2];
    model.back_right_hoof.point[1] = model.back_right_shin.point[1];
    model.back_right_hoof.point[2] = model.back_right_shin.point[2];
    model.front_left_hoof.point[1] = model.front_left_shin.point[1];
    model.front_left_hoof.point[2] = model.front_left_shin.point[2];
    model.front_right_hoof.point[1] = model.front_right_shin.point[1];
    model.front_right_hoof.point[2] = model.front_right_shin.point[2];
    if saddled {
        model.horse_saddle_bottom.point[1] = o * 0.5 + p * 2.0;
        model.horse_saddle_bottom.point[2] = o * 11.0 + p * 2.0;
        model.horse_saddle_front.point[1] = model.horse_saddle_bottom.point[1];
        model.horse_saddle_back.point[1] = model.horse_saddle_bottom.point[1];
        model.horse_left_saddle_rope.point[1] = model.horse_saddle_bottom.point[1];
        model.horse_right_saddle_rope.point[1] = model.horse_saddle_bottom.point[1];
        model.horse_left_saddle_metal.point[1] = model.horse_saddle_bottom.point[1];
        model.horse_right_saddle_metal.point[1] = model.horse_saddle_bottom.point[1];
        model.mule_left_chest.point[1] = model.mule_right_chest.point[1];
        model.horse_saddle_front.point[2] = model.horse_saddle_bottom.point[2];
        model.horse_saddle_back.point[2] = model.horse_saddle_bottom.point[2];
        model.horse_left_saddle_rope.point[2] = model.horse_saddle_bottom.point[2];
        model.horse_right_saddle_rope.point[2] = model.horse_saddle_bottom.point[2];
        model.horse_left_saddle_metal.point[2] = model.horse_saddle_bottom.point[2];
        model.horse_right_saddle_metal.point[2] = model.horse_saddle_bottom.point[2];
        model.mule_left_chest.point[2] = model.mule_right_chest.point[2];
        model.horse_saddle_bottom.angles[0] = model.body.angles[0];
        model.horse_saddle_front.angles[0] = model.body.angles[0];
        model.horse_saddle_back.angles[0] = model.body.angles[0];
        model.horse_left_rein.point[1] = model.head.point[1];
        model.horse_right_rein.point[1] = model.head.point[1];
        model.horse_face_ropes.point[1] = model.head.point[1];
        model.horse_left_face_metal.point[1] = model.head.point[1];
        model.horse_right_face_metal.point[1] = model.head.point[1];
        model.horse_left_rein.point[2] = model.head.point[2];
        model.horse_right_rein.point[2] = model.head.point[2];
        model.horse_face_ropes.point[2] = model.head.point[2];
        model.horse_left_face_metal.point[2] = model.head.point[2];
        model.horse_right_face_metal.point[2] = model.head.point[2];
        model.horse_left_rein.angles[0] = m;
        model.horse_right_rein.angles[0] = m;
        model.horse_face_ropes.angles[0] = model.head.angles[0];
        model.horse_left_face_metal.angles[0] = model.head.angles[0];
        model.horse_right_face_metal.angles[0] = model.head.angles[0];
        model.horse_face_ropes.angles[1] = model.head.angles[1];
        model.horse_left_face_metal.angles[1] = model.head.angles[1];
        model.horse_left_rein.angles[1] = model.head.angles[1];
        model.horse_right_face_metal.angles[1] = model.head.angles[1];
        model.horse_right_rein.angles[1] = model.head.angles[1];
        if ridden {
            model.horse_left_saddle_rope.angles[0] = -1.0471976;
            model.horse_left_saddle_metal.angles[0] = -1.0471976;
            model.horse_right_saddle_rope.angles[0] = -1.0471976;
            model.horse_right_saddle_metal.angles[0] = -1.0471976;
            model.horse_left_saddle_rope.angles[2] = 0.0;
            model.horse_left_saddle_metal.angles[2] = 0.0;
            model.horse_right_saddle_rope.angles[2] = 0.0;
            model.horse_right_saddle_metal.angles[2] = 0.0;
        } else {
            model.horse_left_saddle_rope.angles[0] = t / 3.0;
            model.horse_left_saddle_metal.angles[0] = t / 3.0;
            model.horse_right_saddle_rope.angles[0] = t / 3.0;
            model.horse_right_saddle_metal.angles[0] = t / 3.0;
            model.horse_left_saddle_rope.angles[2] = t / 5.0;
            model.horse_left_saddle_metal.angles[2] = t / 5.0;
            model.horse_right_saddle_rope.angles[2] = -t / 5.0;
            model.horse_right_saddle_metal.angles[2] = -t / 5.0;
        }
    }
    let mut u = (-1.3089 + g * 1.5).min(0.0);
    let tail_yaw = if state.tail_ticks > 0 {
        u = 0.0;
        cos(r * 0.7)
    } else {
        0.0
    };
    for node in [
        &mut model.tail_base,
        &mut model.tail_middle,
        &mut model.tail_tip,
    ] {
        node.angles[1] = tail_yaw;
        node.point[1] = o * 9.0 + p * 3.0;
        node.point[2] = 14.0;
        node.angles[0] = u;
    }
    model.tail_tip.angles[0] -= 0.2618;
    model.head.children = &[];
    let size = match state.kind {
        1 => 0.87,
        2 => 0.92,
        _ => 1.0,
    };
    // RenderHorse.preRenderCallback scales before RenderLiving's model offset.
    let base = base
        * Mat4::from_translation(Vec3::Y * 1.5078125)
        * Mat4::from_scale(Vec3::splat(size))
        * Mat4::from_translation(Vec3::Y * (-1.5078125));
    let texture = match state.kind {
        1 => Texture::Donkey,
        2 => Texture::Mule,
        3 => Texture::HorseZombie,
        4 => Texture::HorseSkeleton,
        _ => [
            Texture::HorseWhite,
            Texture::HorseCreamy,
            Texture::HorseChestnut,
            Texture::HorseBrown,
            Texture::HorseBlack,
            Texture::HorseGray,
            Texture::HorseDarkBrown,
        ][(state.variant & 255).min(6) as usize],
    };
    let marking = if state.kind == 0 {
        match (state.variant >> 8) & 255 {
            1 => Some(Texture::HorseMarkWhite),
            2 => Some(Texture::HorseMarkField),
            3 => Some(Texture::HorseMarkDots),
            4 => Some(Texture::HorseMarkBlackDots),
            _ => None,
        }
    } else {
        None
    };
    let armor = match state.armor {
        1 => Some(Texture::HorseIron),
        2 => Some(Texture::HorseGold),
        3 => Some(Texture::HorseDiamond),
        _ => None,
    };
    for texture in std::iter::once(texture).chain(marking).chain(armor) {
        if saddled && !e.child {
            for node in [
                model.horse_face_ropes,
                model.horse_saddle_bottom,
                model.horse_saddle_front,
                model.horse_saddle_back,
                model.horse_left_saddle_rope,
                model.horse_left_saddle_metal,
                model.horse_right_saddle_rope,
                model.horse_right_saddle_metal,
                model.horse_left_face_metal,
                model.horse_right_face_metal,
            ] {
                node.draw(out, base, texture);
            }
            if ridden {
                model.horse_left_rein.draw(out, base, texture);
                model.horse_right_rein.draw(out, base, texture);
            }
        }
        let legs = if e.child {
            base * Mat4::from_scale(Vec3::new(0.5, 0.75, 0.5))
                * Mat4::from_translation(Vec3::Y * 0.475)
        } else {
            base
        };
        for node in [
            model.back_left_leg,
            model.back_left_shin,
            model.back_left_hoof,
            model.back_right_leg,
            model.back_right_shin,
            model.back_right_hoof,
            model.front_left_leg,
            model.front_left_shin,
            model.front_left_hoof,
            model.front_right_leg,
            model.front_right_shin,
            model.front_right_hoof,
        ] {
            node.draw(out, legs, texture);
        }
        let body = if e.child {
            base * Mat4::from_scale(Vec3::splat(0.5)) * Mat4::from_translation(Vec3::Y * 0.675)
        } else {
            base
        };
        for node in [
            model.body,
            model.tail_base,
            model.tail_middle,
            model.tail_tip,
            model.neck,
            model.mane,
        ] {
            node.draw(out, body, texture);
        }
        let head_base = if e.child {
            base * Mat4::from_scale(Vec3::splat(0.625))
                * Mat4::from_translation(Vec3::new(
                    0.0,
                    0.45 * state.amount[0] + 0.675 * (1.0 - state.amount[0]),
                    0.075 * state.amount[0],
                ))
        } else {
            base
        };
        let ears = if matches!(state.kind, 1 | 2) {
            [model.mule_left_ear, model.mule_right_ear]
        } else {
            [model.horse_left_ear, model.horse_right_ear]
        };
        for ear in ears {
            ear.draw(out, head_base, texture);
        }
        model.head.draw(out, head_base, texture);
        for node in [model.field_178711_b, model.field_178712_c] {
            node.draw(out, model.head.matrix(head_base), texture);
        }
        if state.flags & 8 != 0 && !e.child {
            model.mule_left_chest.draw(out, base, texture);
            model.mule_right_chest.draw(out, base, texture);
        }
    }
}
