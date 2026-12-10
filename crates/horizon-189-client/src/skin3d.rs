//! 3D Skins: a player's second skin layer (hat, jacket, sleeves, trousers)
//! as one voxel per opaque pixel, standing a pixel off the body, for
//! players near the camera. The voxels are worked out once per skin from
//! its pixels and kept until the skin is dropped.
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Players further than this from the camera keep the flat layer.
pub const RANGE: f64 = 12.0;

/// A voxel: its centre in the part's model pixels and the skin pixel it
/// shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voxel {
    pub centre: [f32; 3],
    pub pixel: [u16; 2],
}

/// The second-layer parts, in `models::player`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Hat,
    Jacket,
    RightSleeve,
    LeftSleeve,
    RightTrousers,
    LeftTrousers,
}

/// One skin's voxels per part.
#[derive(Debug, Default)]
pub struct Voxels {
    parts: [Vec<Voxel>; 6],
}

impl Voxels {
    pub fn part(&self, part: Part) -> &[Voxel] {
        &self.parts[part as usize]
    }
}

static CACHE: Mutex<Option<HashMap<u128, Arc<Voxels>>>> = Mutex::new(None);

/// The box a part's layer wraps: texture corner, origin and size, as
/// `models::player` draws them.
fn layout(part: Part, slim: bool) -> ([u16; 2], [f32; 3], [u16; 3]) {
    let arm = if slim { 3 } else { 4 };
    let right_x = if slim { -2.0 } else { -3.0 };
    match part {
        Part::Hat => ([32, 0], [-4.0, -8.0, -4.0], [8, 8, 8]),
        Part::Jacket => ([16, 32], [-4.0, 0.0, -2.0], [8, 12, 4]),
        Part::RightSleeve => ([40, 32], [right_x, -2.0, -2.0], [arm, 12, 4]),
        Part::LeftSleeve => ([48, 48], [-1.0, -2.0, -2.0], [arm, 12, 4]),
        Part::RightTrousers => ([0, 32], [-2.0, 0.0, -2.0], [4, 12, 4]),
        Part::LeftTrousers => ([0, 48], [-2.0, 0.0, -2.0], [4, 12, 4]),
    }
}

/// Works out the voxels from a skin's pixels (64 wide, RGBA). Old 64x32
/// skins have only the hat.
pub fn build(width: u32, height: u32, rgba: &[u8], slim: bool) -> Voxels {
    let opaque = |x: u16, y: u16| {
        let (x, y) = (u32::from(x), u32::from(y));
        x < width && y < height && {
            let i = ((y * width + x) * 4 + 3) as usize;
            rgba.get(i).is_some_and(|&a| a > 127)
        }
    };
    let parts = [
        Part::Hat,
        Part::Jacket,
        Part::RightSleeve,
        Part::LeftSleeve,
        Part::RightTrousers,
        Part::LeftTrousers,
    ];
    let mut out = Voxels::default();
    for part in parts {
        if part != Part::Hat && height < 64 {
            continue;
        }
        let ([u, v], [x, y, z], [dx, dy, dz]) = layout(part, slim);
        let (x2, y2, z2) = (x + f32::from(dx), y + f32::from(dy), z + f32::from(dz));
        let list = &mut out.parts[part as usize];
        let mut face = |u0: u16, v0: u16, w: u16, h: u16, at: &dyn Fn(f32, f32) -> [f32; 3]| {
            for j in 0..h {
                for i in 0..w {
                    let pixel = [u0 + i, v0 + j];
                    if opaque(pixel[0], pixel[1]) {
                        list.push(Voxel {
                            centre: at(f32::from(i) + 0.5, f32::from(j) + 0.5),
                            pixel,
                        });
                    }
                }
            }
        };
        // `ModelBox`'s faces: front (-z), back, the two sides, top, bottom.
        face(u + dz, v + dz, dx, dy, &|i, j| [x + i, y + j, z - 0.5]);
        face(u + 2 * dz + dx, v + dz, dx, dy, &|i, j| {
            [x2 - i, y + j, z2 + 0.5]
        });
        face(u + dz + dx, v + dz, dz, dy, &|i, j| {
            [x2 + 0.5, y + j, z + i]
        });
        face(u, v + dz, dz, dy, &|i, j| [x - 0.5, y + j, z2 - i]);
        face(u + dz, v, dx, dz, &|i, j| [x + i, y - 0.5, z2 - j]);
        face(u + dz + dx, v, dx, dz, &|i, j| [x + i, y2 + 0.5, z2 - j]);
    }
    out
}

/// Keeps a loaded skin's voxels.
pub fn store(uuid: u128, width: u32, height: u32, rgba: &[u8], slim: bool) {
    let voxels = Arc::new(build(width, height, rgba, slim));
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_with(HashMap::new).insert(uuid, voxels);
    }
}

/// Drops skins no longer loaded.
pub fn retain(keep: impl Fn(u128) -> bool) {
    if let Ok(mut cache) = CACHE.lock()
        && let Some(map) = cache.as_mut()
    {
        map.retain(|uuid, _| keep(*uuid));
    }
}

pub fn get(uuid: u128) -> Option<Arc<Voxels>> {
    CACHE.lock().ok()?.as_ref()?.get(&uuid).cloned()
}

/// Appends the voxels under a part's matrix (model pixels), each a cube
/// one pixel wide in its skin pixel's colour, shaded by face.
pub fn emit(
    out: &mut Vec<crate::terrain::Vertex>,
    matrix: Mat4,
    voxels: &[Voxel],
    layer: u32,
    tint: [f32; 3],
) {
    emit_deformed(out, matrix, voxels, layer, tint, &|p| p);
}

/// `emit` with each corner first moved by `deform` (in part pixels): an
/// emote's bent elbow or knee.
pub fn emit_deformed(
    out: &mut Vec<crate::terrain::Vertex>,
    matrix: Mat4,
    voxels: &[Voxel],
    layer: u32,
    tint: [f32; 3],
    deform: &dyn Fn(Vec3) -> Vec3,
) {
    let scale = 1.0 / crate::models::LAYER_SIZE as f32;
    let half = 0.5;
    out.reserve(voxels.len() * 36);
    for voxel in voxels {
        let c = Vec3::from(voxel.centre);
        let corner = |dx: f32, dy: f32, dz: f32| {
            matrix.transform_point3(deform(c + Vec3::new(dx * half, dy * half, dz * half)))
        };
        let p = [
            corner(-1.0, -1.0, -1.0),
            corner(1.0, -1.0, -1.0),
            corner(1.0, 1.0, -1.0),
            corner(-1.0, 1.0, -1.0),
            corner(-1.0, -1.0, 1.0),
            corner(1.0, -1.0, 1.0),
            corner(1.0, 1.0, 1.0),
            corner(-1.0, 1.0, 1.0),
        ];
        let uv = [
            (f32::from(voxel.pixel[0]) + 0.5) * scale,
            (f32::from(voxel.pixel[1]) + 0.5) * scale,
        ];
        let centre = matrix.transform_point3(deform(c));
        for quad in [
            [0, 1, 2, 3],
            [5, 4, 7, 6],
            [4, 0, 3, 7],
            [1, 5, 6, 2],
            [4, 5, 1, 0],
            [3, 2, 6, 7],
        ] {
            let q = quad.map(|i| p[i]);
            let normal = (q[1] - q[0]).cross(q[2] - q[0]);
            if normal.length_squared() == 0.0 {
                continue;
            }
            let normal = normal.normalize();
            let outward = normal.dot((q[0] + q[2]) * 0.5 - centre) >= 0.0;
            let order = if outward {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            let facing = if outward { normal } else { -normal };
            let light = crate::models::face_light(facing);
            let color = tint.map(|channel| channel * light);
            out.extend(order.map(|i| crate::terrain::Vertex {
                position: q[i].to_array(),
                uv,
                layer,
                color,
                hurt: 0.0,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_opaque_pixels_become_voxels() {
        let (w, h) = (64u32, 64u32);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        // One opaque pixel on the hat's front (32 + 8, 0 + 8) and one on the
        // jacket's front (16 + 4, 32 + 4).
        for (x, y) in [(40u32, 8u32), (20, 36)] {
            rgba[((y * w + x) * 4 + 3) as usize] = 255;
        }
        let v = build(w, h, &rgba, false);
        assert_eq!(v.part(Part::Hat).len(), 1);
        assert_eq!(v.part(Part::Hat)[0].centre, [-3.5, -7.5, -4.5]);
        assert_eq!(v.part(Part::Jacket).len(), 1);
        assert!(v.part(Part::RightSleeve).is_empty());
        // A legacy 64x32 skin keeps only its hat.
        let old = build(w, 32, &rgba[..(w * 32 * 4) as usize], false);
        assert_eq!(old.part(Part::Hat).len(), 1);
        assert!(old.part(Part::Jacket).is_empty());
    }
}
