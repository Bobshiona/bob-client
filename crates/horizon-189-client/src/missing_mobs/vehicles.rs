//! RenderBoat and RenderMinecart transforms, vanilla 1.8.9.
use super::*;
pub(super) fn render(
    out: &mut Vec<Vertex>,
    id: i32,
    e: &Entity,
    p: f32,
    origin: [i64; 3],
    registry: Option<&crate::terrain::Registry>,
) {
    let boat = e.kind == Kind::Object(1);
    let pose = e.vehicle_pose.as_deref();
    let mut at =
        std::array::from_fn(|i| e.previous[i] + (e.position[i] - e.previous[i]) * f64::from(p));
    let mut yaw = lerp_angle(e.previous_body_yaw, e.body_yaw, p);
    let mut pitch = lerp(e.previous_pitch, e.pitch, p);
    if !boat
        && let Some(pose) = pose
        && let Some(center) = pose.rails.project(at)
    {
        let front = pose.rails.offset(at, 0.30000001192092896).unwrap_or(center);
        let back = pose
            .rails
            .offset(at, -0.30000001192092896)
            .unwrap_or(center);
        at = [center[0], (front[1] + back[1]) * 0.5, center[2]];
        let delta = std::array::from_fn::<_, 3, _>(|i| back[i] - front[i]);
        let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
        if length > 0.0 {
            let d = delta.map(|v| v / length);
            yaw = d[2].atan2(d[0]).to_degrees() as f32;
            pitch = (d[1].atan() * 73.0) as f32;
        }
    }
    let mut base = Mat4::from_translation(Vec3::from_array(std::array::from_fn(|i| {
        (at[i] - origin[i] as f64) as f32
    })));
    if !boat {
        // RenderMinecart's stable per-entity sub-pixel jitter (Java long wraps).
        let mut seed = i64::from(id).wrapping_mul(493286711);
        seed = seed
            .wrapping_mul(seed)
            .wrapping_mul(4392167121)
            .wrapping_add(seed.wrapping_mul(98761));
        let jitter =
            [16, 20, 24].map(|shift| ((((seed >> shift) & 7) as f32 + 0.5) / 8.0 - 0.5) * 0.004);
        base *= Mat4::from_translation(Vec3::from_array(jitter));
    }
    base = base
        * Mat4::from_translation(Vec3::Y * if boat { 0.25 } else { 0.375 })
        * Mat4::from_rotation_y((180.0 - yaw).to_radians());
    if !boat {
        base *= Mat4::from_rotation_z((-pitch).to_radians());
    }
    if let Some(pose) = pose {
        let time = pose.hit_ticks as f32 - p;
        let damage = (pose.damage - p).max(0.0);
        if time > 0.0 {
            base *= Mat4::from_rotation_x(
                (sin(time) * time * damage / 10.0 * pose.direction as f32).to_radians(),
            );
        }
    }
    if !boat && let Some(registry) = registry {
        let display = if let Some(pose) = pose.filter(|v| v.custom) {
            let raw = pose.display as u32;
            Some(horizon_world_189::BlockState(
                (((raw & 4095) << 4) | ((raw >> 12) & 15)) as u16,
            ))
        } else {
            let block = match e.data {
                1 => 54,
                2 => {
                    if pose.is_some_and(|v| v.powered) {
                        62
                    } else {
                        61
                    }
                }
                3 => 46,
                4 => 52,
                5 => 154,
                6 => 137,
                _ => 0,
            };
            (block != 0).then_some(horizon_world_189::BlockState(
                (block << 4) | if block == 61 || block == 62 { 2 } else { 0 },
            ))
        };
        if let Some(state) = display {
            let offset = pose.filter(|v| v.custom).map_or(6, |v| v.offset);
            // renderBlockBrightness rotates the unit block +90 Y before
            // emitting its uncentred model; block_model centres it for us.
            let m = base
                * Mat4::from_scale(Vec3::splat(0.75))
                * Mat4::from_translation(Vec3::Y * (offset as f32 / 16.0))
                * Mat4::from_rotation_y(PI / 2.0);
            if state.block_id() == 54 || state.block_id() == 146 || state.block_id() == 130 {
                let start = out.len();
                let kind = if state.block_id() == 130 {
                    ChestKind::Ender
                } else if state.block_id() == 146 {
                    ChestKind::Trapped
                } else {
                    ChestKind::Normal
                };
                chest(out, Vec3::ZERO, 2, kind, None, 1.0, 0.0);
                let m = m * Mat4::from_translation(Vec3::splat(-0.5));
                for vertex in &mut out[start..] {
                    vertex.position = m
                        .transform_point3(Vec3::from_array(vertex.position))
                        .to_array();
                }
            } else {
                registry.block_model(out, state, m, 1.0);
            }
        }
    }
    let base = base * Mat4::from_scale(Vec3::new(-1.0, -1.0, 1.0));
    if boat {
        for &node in BOAT_BOAT_SIDES {
            node.draw(out, base, Texture::Boat);
        }
    } else {
        for (i, &node) in MINECART_SIDE_MODELS.iter().enumerate() {
            let node = if i == 5 {
                Node {
                    point: [node.point[0], 4.1, node.point[2]],
                    ..node
                }
            } else {
                node
            };
            node.draw(out, base, Texture::Minecart);
        }
    }
}
