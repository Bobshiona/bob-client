//! Skull item identities and the existing asynchronous skin pipeline.
//! Cache state stays off Renderer/UI/App's performance-sensitive inline layout.
use crate::{models, skins, terrain::Vertex, ui::Canvas};
use glam::{Mat4, Vec3};
use horizon_protocol_47::{nbt::Item, player_list::Profile};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, LazyLock},
};

const CAPACITY: usize = 128;
const LIVE_FRAMES: u64 = 120;
struct Entry {
    owner: horizon_world_189::block_entities::Owner,
    layer: u32,
    touched: u64,
}
#[derive(Default)]
struct Cache {
    entries: HashMap<String, Entry>,
    requests: Vec<(u128, Arc<Profile>)>,
    requests_dirty: bool,
    bindings_dirty: bool,
    frame: u64,
}
thread_local! { static CACHE: RefCell<Option<Box<Cache>>> = const { RefCell::new(None) }; }

fn texture(item: &Item) -> Option<&str> {
    if item.id != 397 || item.damage != 3 {
        return None;
    }
    item.nbt
        .as_ref()?
        .get("SkullOwner")?
        .get("Properties")?
        .get("textures")?
        .as_list()
        .first()?
        .get("Value")?
        .as_str()
        .filter(|v| v.len() <= 8192)
}
fn kind(item: &Item) -> u8 {
    if (0..=4).contains(&item.damage) {
        item.damage as u8
    } else {
        0
    }
}

pub fn layer(item: &Item) -> u32 {
    let fallback = models::skull_texture(kind(item)) as u32;
    let Some(value) = texture(item) else {
        return fallback;
    };
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let cache = slot.get_or_insert_with(|| Box::new(Cache::default()));
        if let Some(entry) = cache.entries.get_mut(value) {
            let expired = cache.frame.saturating_sub(entry.touched) >= LIVE_FRAMES;
            entry.touched = cache.frame;
            if expired {
                entry.layer = fallback;
            }
            let layer = entry.layer;
            if expired {
                cache.requests_dirty = true;
                cache.bindings_dirty = true;
            }
            return layer;
        }
        let Some(owner) = horizon_world_189::block_entities::Owner::from_item(item) else {
            return fallback;
        };
        if cache.entries.len() == CAPACITY
            && let Some(key) = cache
                .entries
                .iter()
                .min_by_key(|(_, e)| e.touched)
                .map(|(key, _)| key.clone())
        {
            cache.entries.remove(&key);
        }
        cache.entries.insert(
            value.to_owned(),
            Entry {
                owner,
                layer: fallback,
                touched: cache.frame,
            },
        );
        cache.requests_dirty = true;
        cache.bindings_dirty = true;
        fallback
    })
}
pub fn begin_frame() {
    CACHE.with(|c| {
        if let Some(cache) = c.borrow_mut().as_mut() {
            cache.frame = cache.frame.wrapping_add(1);
            if cache.frame.is_multiple_of(30) {
                cache.requests_dirty = true;
                cache.bindings_dirty = true;
            }
        }
    });
}
pub fn with_profiles<T>(f: impl FnOnce(&[(u128, Arc<Profile>)]) -> T) -> T {
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(cache) = slot.as_mut() else {
            return f(&[]);
        };
        if cache.requests_dirty {
            cache.requests.clear();
            cache.requests.extend(
                cache
                    .entries
                    .values()
                    .filter(|e| cache.frame.saturating_sub(e.touched) < LIVE_FRAMES)
                    .map(|e| (e.owner.uuid, e.owner.profile.clone())),
            );
            cache.requests_dirty = false;
        }
        f(&cache.requests)
    })
}
pub fn bindings_changed() {
    CACHE.with(|c| {
        if let Some(cache) = c.borrow_mut().as_mut() {
            cache.bindings_dirty = true;
        }
    });
}
pub fn sync(bindings: &skins::Bindings) {
    CACHE.with(|c| {
        if let Some(cache) = c.borrow_mut().as_mut()
            && cache.bindings_dirty
        {
            for e in cache.entries.values_mut() {
                e.layer = bindings
                    .get(&e.owner.uuid)
                    .map_or(models::Texture::Steve as u32, |b| b.skin);
            }
            cache.bindings_dirty = false;
        }
    });
}
pub fn clear() {
    CACHE.with(|c| *c.borrow_mut() = None);
}

/// RenderItem.renderItem / TileEntityItemStackRenderer.renderByItem (bfi).
pub fn mesh(out: &mut Vec<Vertex>, m: Mat4, item: &Item) {
    models::item_skull(out, m, kind(item), layer(item));
}
struct Face {
    corners: [[f32; 2]; 4],
    uv: [[f32; 2]; 4],
    color: [f32; 4],
}
fn icon_faces(player: bool) -> Vec<Face> {
    // BuiltInModel.isGui3d=true; setupGuiTransform, then skull's GUI display.
    let m = Mat4::from_translation(Vec3::new(8.0, 8.0, 0.0))
        * Mat4::from_scale(Vec3::new(20.0, 20.0, -20.0))
        * Mat4::from_rotation_x(210_f32.to_radians())
        * Mat4::from_rotation_y((-135_f32).to_radians())
        * Mat4::from_rotation_y(std::f32::consts::PI)
        * Mat4::from_scale(Vec3::splat(0.7));
    let mut vertices = Vec::new();
    models::item_skull(&mut vertices, m, if player { 3 } else { 0 }, 0);
    let mut faces: Vec<_> = vertices
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|face| {
            let [a, b, c] = [face[0], face[1], face[2]].map(|v| Vec3::from(v.position));
            (b - a).cross(c - a).z > 0.0
        })
        .collect();
    faces.sort_by(|a, b| {
        let depth = |f: &&[Vertex; 6]| f.iter().map(|v| v.position[2]).sum::<f32>();
        depth(a).total_cmp(&depth(b))
    });
    faces
        .into_iter()
        .map(|face| {
            let [r, g, b] = face[0].color;
            // ModelBox re-winds mirrored faces. Recover the four boundary
            // vertices from either triangle order, rather than duplicating
            // the shared diagonal and losing half the face.
            let order = if face[1].position == face[5].position {
                [0, 4, 1, 2]
            } else {
                [0, 1, 2, 5]
            };
            Face {
                corners: order.map(|i| [face[i].position[0], face[i].position[1]]),
                uv: order.map(|i| face[i].uv),
                color: [r, g, b, 1.0],
            }
        })
        .collect()
}
static ICONS: LazyLock<[Vec<Face>; 2]> = LazyLock::new(|| [icon_faces(false), icon_faces(true)]);
pub fn icon(canvas: &mut Canvas<'_>, item: &Item, x: f32, y: f32) -> bool {
    if item.id != 397 {
        return false;
    }
    let layer = layer(item);
    for face in &ICONS[usize::from(item.damage == 3)] {
        canvas.entity_quad(
            face.corners.map(|p| [p[0] + x, p[1] + y]),
            face.uv,
            layer,
            face.color,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(value: &str) -> Item {
        use horizon_protocol_47::nbt::Tag;
        Item {
            id: 397,
            count: 1,
            damage: 3,
            nbt: Some(Tag::Compound(vec![(
                "SkullOwner".into(),
                Tag::Compound(vec![
                    (
                        "Id".into(),
                        Tag::String("00000000-0000-0000-0000-00000000002a".into()),
                    ),
                    (
                        "Properties".into(),
                        Tag::Compound(vec![(
                            "textures".into(),
                            Tag::List(vec![Tag::Compound(vec![(
                                "Value".into(),
                                Tag::String(value.into()),
                            )])]),
                        )]),
                    ),
                ]),
            )])),
        }
    }
    #[test]
    fn heads_share_textures_and_do_not_reuse_a_stale_slot_after_inactivity() {
        clear();
        let a = item("e30=");
        let b = item("eyJ4IjoxfQ==");
        assert_eq!(layer(&a), models::Texture::Steve as u32);
        let id = with_profiles(|profiles| {
            assert_eq!(profiles.len(), 1);
            profiles[0].0
        });
        let mut bindings = skins::Bindings::default();
        bindings.insert(
            id,
            skins::Binding {
                skin: 900,
                cape: None,
                slim: false,
            },
        );
        sync(&bindings);
        assert_eq!(layer(&a), 900);
        layer(&b);
        with_profiles(|profiles| {
            assert_eq!(profiles.len(), 2);
            assert_ne!(
                profiles[0].0, profiles[1].0,
                "same owner Id, different textures"
            );
        });
        for _ in 0..LIVE_FRAMES {
            begin_frame();
        }
        with_profiles(|profiles| assert!(profiles.is_empty()));
        assert_eq!(
            layer(&a),
            models::Texture::Steve as u32,
            "expired GPU slots must not be sampled"
        );
        with_profiles(|profiles| assert_eq!(profiles.len(), 1));
        for i in 0..130 {
            layer(&item(&format!("fixture-{i}")));
        }
        CACHE.with(|c| assert_eq!(c.borrow().as_ref().unwrap().entries.len(), CAPACITY));
        clear();
        with_profiles(|profiles| assert!(profiles.is_empty()));
    }
    #[test]
    fn builtin_skull_is_centered_and_inventory_quads_stay_in_the_slot() {
        let mut out = Vec::new();
        models::item_skull(&mut out, Mat4::IDENTITY, 0, 9);
        for axis in 0..3 {
            let lo = out
                .iter()
                .map(|v| v.position[axis])
                .fold(f32::INFINITY, f32::min);
            let hi = out
                .iter()
                .map(|v| v.position[axis])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(
                (lo + 0.25).abs() < 0.000001 && (hi - 0.25).abs() < 0.000001,
                "{lo}..{hi}"
            );
        }
        assert_eq!(out.len(), 36);
        for faces in ICONS.iter() {
            assert!(!faces.is_empty());
            for face in faces {
                for i in 0..4 {
                    for j in i + 1..4 {
                        assert_ne!(
                            face.corners[i], face.corners[j],
                            "a projected face must retain all four corners"
                        );
                    }
                }
                for [x, y] in face.corners {
                    assert!((0.0..16.0).contains(&x) && (0.0..16.0).contains(&y));
                }
            }
        }
    }
}
