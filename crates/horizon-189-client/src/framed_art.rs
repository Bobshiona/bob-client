//! Vanilla 1.8.9 RenderItemFrame, RenderPainting and MapItemRenderer.
//! Map residency is bounded, boxed and local to the render thread: no inline
//! App/Renderer/Scene state or network-thread GPU calls.
use crate::{
    models::{self, Texture, pixel_quad},
    terrain::{Registry, Vertex},
};
use glam::{Mat4, Vec3};
use horizon_world_189::entities::{
    Entity,
    hanging::{ART, MapData},
};
use std::{cell::RefCell, collections::HashMap, sync::Arc};
pub const MAP_LAYERS: u32 = 64;
struct Slot {
    data: Arc<MapData>,
    slot: u32,
    layer: u32,
    used: u64,
}
#[derive(Default)]
struct Cache {
    slots: HashMap<i32, Slot>,
    frame: u64,
    rgba: Vec<u8>,
}
thread_local! {static CACHE:RefCell<Option<Box<Cache>>>=const{RefCell::new(None)};}
pub fn clear() {
    CACHE.with(|c| *c.borrow_mut() = None);
}
pub fn sync(scene: &crate::scene::Scene, queue: &wgpu::Queue, entities: &[(i32, Entity)]) {
    if !entities.iter().any(|(_, e)| e.framed_map.is_some()) {
        return;
    }
    CACHE.with(|cell| {
        let mut storage = cell.borrow_mut();
        let cache = storage.get_or_insert_with(Default::default);
        cache.frame = cache.frame.wrapping_add(1);
        let frame = cache.frame;
        // Pin all already-resident visible maps before choosing any victim.
        for (_, e) in entities {
            if let Some(item) = e.item.as_ref().filter(|i| i.id == 358)
                && e.framed_map.is_some()
                && let Some(slot) = cache.slots.get_mut(&i32::from(item.damage))
            {
                slot.used = frame;
            }
        }
        for (_, e) in entities {
            let Some(data) = &e.framed_map else { continue };
            let Some(item) = e.item.as_ref().filter(|i| i.id == 358) else {
                continue;
            };
            let id = i32::from(item.damage);
            if let Some(slot) = cache.slots.get_mut(&id) {
                slot.used = frame;
                if Arc::ptr_eq(&slot.data, data) {
                    continue;
                }
                if Arc::ptr_eq(&slot.data.pixels, &data.pixels) {
                    slot.data = Arc::clone(data);
                    continue;
                }
            }
            let slot = if let Some(slot) = cache.slots.get(&id) {
                slot.slot
            } else if cache.slots.len() < MAP_LAYERS as usize {
                (0..MAP_LAYERS)
                    .find(|s| cache.slots.values().all(|v| v.slot != *s))
                    .unwrap_or(0)
            } else {
                let Some((&key, old)) = cache
                    .slots
                    .iter()
                    .filter(|(_, s)| s.used != frame)
                    .min_by_key(|(_, s)| s.used)
                else {
                    continue;
                };
                let slot = old.slot;
                cache.slots.remove(&key);
                slot
            };
            data.rgba(&mut cache.rgba);
            if let Some(layer) = scene.upload_map(queue, slot, &cache.rgba) {
                cache.slots.insert(
                    id,
                    Slot {
                        data: Arc::clone(data),
                        slot,
                        layer,
                        used: frame,
                    },
                );
            }
        }
    });
}
fn map_layer(id: i32, data: &Arc<MapData>) -> Option<u32> {
    CACHE.with(|c| {
        c.borrow()
            .as_ref()?
            .slots
            .get(&id)
            .filter(|s| Arc::ptr_eq(&s.data, data))
            .map(|s| s.layer)
    })
}
fn translation(at: [f64; 3], origin: [i64; 3]) -> Mat4 {
    Mat4::from_translation(Vec3::from_array(std::array::from_fn(|i| {
        (at[i] - origin[i] as f64) as f32
    })))
}
pub fn frame(
    out: &mut Vec<Vertex>,
    e: &Entity,
    origin: [i64; 3],
    registry: &Registry,
    glint: &mut Vec<Vertex>,
    millis: u64,
) {
    let Some(h) = &e.hanging else { return };
    let base = translation(h.anchor.map(|v| f64::from(v) + 0.5), origin)
        * Mat4::from_rotation_y((180.0 - f32::from(h.facing) * 90.0).to_radians());
    let is_map = e.item.as_ref().is_some_and(|i| i.id == 358);
    registry.frame_model(out, is_map, base);
    let Some(item) = &e.item else { return };
    let rotation = if is_map {
        (e.frame_rotation % 4) * 2
    } else {
        e.frame_rotation
    };
    let m = base
        * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.4375))
        * Mat4::from_rotation_z(f32::from(rotation) * std::f32::consts::FRAC_PI_4);
    if is_map {
        if let Some(data) = &e.framed_map
            && let Some(layer) = map_layer(i32::from(item.damage), data)
        {
            let m = m
                * Mat4::from_rotation_z(std::f32::consts::PI)
                * Mat4::from_scale(Vec3::splat(1.0 / 128.0))
                * Mat4::from_translation(Vec3::new(-64.0, -64.0, -1.0));
            pixel_quad(
                out,
                m,
                [
                    [0.0, 128.0, -0.01],
                    [128.0, 128.0, -0.01],
                    [128.0, 0.0, -0.01],
                    [0.0, 0.0, -0.01],
                ],
                [[0.0, 128.0], [128.0, 128.0], [128.0, 0.0], [0.0, 0.0]],
                layer,
                [1.0; 3],
            );
            for (i, [packed, x, y]) in data
                .icons
                .iter()
                .copied()
                .filter(|[packed, _, _]| packed >> 4 == 1)
                .enumerate()
            {
                // MapItemRenderer's in-frame flag draws only green frame markers.
                if packed >> 4 != 1 {
                    continue;
                }
                let icon = m
                    * Mat4::from_translation(Vec3::new(
                        f32::from(x as i8) / 2.0 + 64.0,
                        f32::from(y as i8) / 2.0 + 64.0,
                        -0.02,
                    ))
                    * Mat4::from_rotation_z(f32::from(packed & 15) * std::f32::consts::TAU / 16.0)
                    * Mat4::from_scale(Vec3::new(4.0, 4.0, 3.0))
                    * Mat4::from_translation(Vec3::new(-0.125, 0.125, 0.0));
                pixel_quad(
                    out,
                    icon,
                    [
                        [-1.0, 1.0, -(i as f32) * 0.001],
                        [1.0, 1.0, -(i as f32) * 0.001],
                        [1.0, -1.0, -(i as f32) * 0.001],
                        [-1.0, -1.0, -(i as f32) * 0.001],
                    ],
                    [[8.0, 0.0], [16.0, 0.0], [16.0, 8.0], [8.0, 8.0]],
                    Texture::MapIcons as u32,
                    [1.0; 3],
                );
            }
        }
        return;
    }
    let start = out.len();
    let mut m = m * Mat4::from_scale(Vec3::splat(0.5));
    if item.id == 397 {
        crate::head_items::mesh(out, m * Mat4::from_rotation_y(std::f32::consts::PI), item);
    } else if models::is_block_item(item) {
        registry.held_block(out, item, m);
    } else {
        m *=
            Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_translation(Vec3::splat(-0.5));
        if let Some(layer) = registry.item_layer(item) {
            registry.item_mesh(out, layer, m, [1.0; 3]);
        }
    }
    if item.id != 397
        && models::has_glint(item)
        && let Some(layer) = registry.sprite("enchanted_item_glint")
    {
        models::item_glint(glint, &out[start..], layer, millis);
    }
}
/// One 16px painting tile never crosses a 128px texture quadrant; keep all
/// original texels rather than shrinking the 256px atlas.
fn painting_quad(out: &mut Vec<Vertex>, m: Mat4, corners: [[f32; 3]; 4], uv: [[f32; 2]; 4]) {
    let min_u = uv.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let min_v = uv.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let tile = [(min_u / 128.0).floor(), (min_v / 128.0).floor()];
    let layer = Texture::Painting00 as u32 + tile[0] as u32 + 2 * tile[1] as u32;
    pixel_quad(
        out,
        m,
        corners,
        uv.map(|[u, v]| [u - tile[0] * 128.0, v - tile[1] * 128.0]),
        layer,
        [1.0; 3],
    );
}
pub fn painting(out: &mut Vec<Vertex>, e: &Entity, partial: f32, origin: [i64; 3]) {
    let Some(h) = &e.hanging else { return };
    let (_, [w, h, ox, oy]) = ART[h.art];
    let at = std::array::from_fn(|i| {
        e.previous[i] + (e.position[i] - e.previous[i]) * f64::from(partial)
    });
    let m = translation(at, origin)
        * Mat4::from_rotation_y((180.0 - e.yaw).to_radians())
        * Mat4::from_scale(Vec3::splat(1.0 / 16.0));
    for i in 0..w / 16 {
        for j in 0..h / 16 {
            let x0 = -(w as f32) / 2.0 + f32::from(i * 16);
            let x1 = x0 + 16.0;
            let y0 = -(h as f32) / 2.0 + f32::from(j * 16);
            let y1 = y0 + 16.0;
            let u1 = f32::from(ox + w - i * 16);
            let u0 = u1 - 16.0;
            let v1 = f32::from(oy + h - j * 16);
            let v0 = v1 - 16.0;
            painting_quad(
                out,
                m,
                [
                    [x1, y0, -0.5],
                    [x0, y0, -0.5],
                    [x0, y1, -0.5],
                    [x1, y1, -0.5],
                ],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            );
            painting_quad(
                out,
                m,
                [[x1, y1, 0.5], [x0, y1, 0.5], [x0, y0, 0.5], [x1, y0, 0.5]],
                [[192.0, 0.0], [208.0, 0.0], [208.0, 16.0], [192.0, 16.0]],
            );
            painting_quad(
                out,
                m,
                [[x1, y1, -0.5], [x0, y1, -0.5], [x0, y1, 0.5], [x1, y1, 0.5]],
                [[192.0, 0.5], [208.0, 0.5], [208.0, 0.5], [192.0, 0.5]],
            );
            painting_quad(
                out,
                m,
                [[x1, y0, 0.5], [x0, y0, 0.5], [x0, y0, -0.5], [x1, y0, -0.5]],
                [[192.0, 0.5], [208.0, 0.5], [208.0, 0.5], [192.0, 0.5]],
            );
            painting_quad(
                out,
                m,
                [[x1, y0, -0.5], [x1, y1, -0.5], [x1, y1, 0.5], [x1, y0, 0.5]],
                [[192.5, 0.0], [192.5, 16.0], [192.5, 16.0], [192.5, 0.0]],
            );
            painting_quad(
                out,
                m,
                [[x0, y0, 0.5], [x0, y1, 0.5], [x0, y1, -0.5], [x0, y0, -0.5]],
                [[192.5, 0.0], [192.5, 16.0], [192.5, 16.0], [192.5, 0.0]],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Run tools/test_189_hanging_art.py against the owned game"]
    fn owned_hanging_art() {
        let Some(path) = std::env::var_os("BOB_HANGING_REFERENCE") else {
            eprintln!("Run tools/test_189_hanging_art.py");
            return;
        };
        let reference: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        for ((title, rect), art) in ART.iter().zip(reference["paintings"].as_array().unwrap()) {
            assert_eq!(*title, art[0].as_str().unwrap());
            for (i, v) in rect.iter().enumerate() {
                assert_eq!(u64::from(*v), art[i + 1].as_u64().unwrap());
            }
        }
        let mut data = MapData::default();
        for (i, p) in Arc::make_mut(&mut data.pixels).iter_mut().enumerate() {
            *p = (i % 144) as u8;
        }
        let mut rgba = Vec::new();
        data.rgba(&mut rgba);
        for i in 4..144 {
            let argb = reference["colours"][i].as_i64().unwrap() as u32;
            assert_eq!(
                &rgba[i * 4..i * 4 + 4],
                &[
                    (argb >> 16) as u8,
                    (argb >> 8) as u8,
                    argb as u8,
                    (argb >> 24) as u8
                ]
            );
        }
        for (i, (_, [w, h, _, _])) in ART.iter().enumerate() {
            let mut entities = horizon_world_189::entities::Entities::default();
            entities.apply(horizon_protocol_47::entities::EntityPacket::SpawnPainting {
                id: 1,
                title: ART[i].0.into(),
                anchor: [0, 4, 0],
                facing: 0,
            });
            let entity = entities.get(1).unwrap();
            let mut vertices = Vec::new();
            painting(&mut vertices, entity, 0.0, [0; 3]);
            assert_eq!(
                vertices.len(),
                usize::from(w / 16) * usize::from(h / 16) * 72
            );
            assert!(
                vertices
                    .iter()
                    .all(|v| v.uv.iter().all(|v| (0.0..=1.0).contains(v)))
            );
        }
    }
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    #[test]
    #[ignore = "Requires HORIZON_189_TEST_JAR pointing at owned resources"]
    fn owned_frame_models_and_painting_tiles_keep_their_geometry_and_pixels()
    -> Result<(), Box<dyn std::error::Error>> {
        let path = std::env::var_os("HORIZON_189_TEST_JAR").ok_or("Set HORIZON_189_TEST_JAR")?;
        let path = std::path::Path::new(&path);
        let registry = Registry::open(path)?;
        for (map, edge) in [(false, 0.375f32), (true, 0.5)] {
            let mut vertices = Vec::new();
            registry.frame_model(&mut vertices, map, Mat4::IDENTITY);
            assert_eq!(vertices.len(), 132);
            for axis in 0..2 {
                let low = vertices
                    .iter()
                    .map(|v| v.position[axis])
                    .fold(f32::INFINITY, f32::min);
                let high = vertices
                    .iter()
                    .map(|v| v.position[axis])
                    .fold(f32::NEG_INFINITY, f32::max);
                assert_eq!((low, high), (-edge, edge));
            }
        }
        let assets = horizon_assets_189::Assets::open_with_packs(path, &[])?;
        let image = assets
            .texture_at_vanilla_size("minecraft:painting/paintings_kristoffer_zetterstrand")?;
        for y in 0..256usize {
            for x in 0..256usize {
                let layer = Texture::Painting00 as usize + x / 128 + (y / 128) * 2;
                let to = ((y % 128) * 128 + x % 128) * 4;
                let from = (y * 256 + x) * 4;
                assert_eq!(
                    &registry.entity_textures[layer].rgba[to..to + 4],
                    &image.rgba[from..from + 4]
                );
            }
        }
        Ok(())
    }
}
