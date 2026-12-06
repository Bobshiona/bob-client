//! EntityHanging geometry and client map storage, vanilla 1.8.9.
use horizon_protocol_47::entities::MapUpdate;
use std::sync::Arc;
#[derive(Clone, Debug)]
pub struct Hanging {
    pub anchor: [i32; 3],
    pub facing: u8,
    pub art: usize,
}
/// EnumArt: title, pixel width/height, atlas x/y, verified by owned reflection.
pub const ART: [(&str, [u16; 4]); 26] = [
    ("Kebab", [16, 16, 0, 0]),
    ("Aztec", [16, 16, 16, 0]),
    ("Alban", [16, 16, 32, 0]),
    ("Aztec2", [16, 16, 48, 0]),
    ("Bomb", [16, 16, 64, 0]),
    ("Plant", [16, 16, 80, 0]),
    ("Wasteland", [16, 16, 96, 0]),
    ("Pool", [32, 16, 0, 32]),
    ("Courbet", [32, 16, 32, 32]),
    ("Sea", [32, 16, 64, 32]),
    ("Sunset", [32, 16, 96, 32]),
    ("Creebet", [32, 16, 128, 32]),
    ("Wanderer", [16, 32, 0, 64]),
    ("Graham", [16, 32, 16, 64]),
    ("Match", [32, 32, 0, 128]),
    ("Bust", [32, 32, 32, 128]),
    ("Stage", [32, 32, 64, 128]),
    ("Void", [32, 32, 96, 128]),
    ("SkullAndRoses", [32, 32, 128, 128]),
    ("Wither", [32, 32, 160, 128]),
    ("Fighters", [64, 32, 0, 96]),
    ("Pointer", [64, 64, 0, 192]),
    ("Pigscene", [64, 64, 64, 192]),
    ("BurningSkull", [64, 64, 128, 192]),
    ("Skeleton", [64, 48, 192, 64]),
    ("DonkeyKong", [64, 48, 192, 112]),
];
impl Hanging {
    pub fn dimensions(&self) -> [u16; 2] {
        let [w, h, _, _] = ART[self.art].1;
        [w, h]
    }
    pub fn center(&self, painting: bool) -> [f64; 3] {
        let [x, y, z] = self.anchor.map(|v| f64::from(v) + 0.5);
        let [dx, dz] =
            [[0.0, 1.0], [-1.0, 0.0], [0.0, -1.0], [1.0, 0.0]][usize::from(self.facing % 4)];
        let [w, h] = if painting {
            self.dimensions()
        } else {
            [12, 12]
        };
        let offset = |size: u16| if size.is_multiple_of(32) { 0.5 } else { 0.0 };
        // rotateYCCW: west-facing horizontal paintings shift toward south.
        [
            x - dx * 0.46875 + dz * offset(w),
            y + offset(h),
            z - dz * 0.46875 - dx * offset(w),
        ]
    }
}
#[derive(Clone, Debug)]
pub struct MapData {
    pub pixels: Arc<[u8; 16384]>,
    pub icons: Vec<[u8; 3]>,
    pub scale: u8,
}
impl Default for MapData {
    fn default() -> Self {
        Self {
            pixels: Arc::new([0; 16384]),
            icons: Vec::new(),
            scale: 0,
        }
    }
}
impl MapData {
    pub fn update(&mut self, patch: MapUpdate) {
        self.scale = patch.scale;
        self.icons = patch.icons;
        let [x, y, w, h] = patch.rect.map(usize::from);
        if x + w > 128 || y + h > 128 || patch.pixels.len() != w * h {
            return;
        }
        for row in 0..h {
            Arc::make_mut(&mut self.pixels)[(y + row) * 128 + x..(y + row) * 128 + x + w]
                .copy_from_slice(&patch.pixels[row * w..row * w + w]);
        }
    }
    /// MapColor.getMapColor, preserving integer channel multiplication.
    pub fn rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(128 * 128 * 4);
        for (i, &index) in self.pixels.iter().enumerate() {
            let base = PALETTE[usize::from(index / 4)];
            let shade = [180, 220, 255, 135][usize::from(index & 3)];
            let rgb = [16, 8, 0].map(|shift| (((base >> shift) & 255) * shade / 255) as u8);
            let alpha = if index / 4 == 0 {
                16 + (((i + i / 128) & 1) * 8) as u8
            } else {
                255
            };
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        }
    }
}
const PALETTE: [u32; 64] = [
    0x0, 0x7fb238, 0xf7e9a3, 0xc7c7c7, 0xff0000, 0xa0a0ff, 0xa7a7a7, 0x7c00, 0xffffff, 0xa4a8b8,
    0x976d4d, 0x707070, 0x4040ff, 0x8f7748, 0xfffcf5, 0xd87f33, 0xb24cd8, 0x6699d8, 0xe5e533,
    0x7fcc19, 0xf27fa5, 0x4c4c4c, 0x999999, 0x4c7f99, 0x7f3fb2, 0x334cb2, 0x664c33, 0x667f33,
    0x993333, 0x191919, 0xfaee4d, 0x5cdbd5, 0x4a80ff, 0xd93a, 0x815631, 0x700200, 0x0, 0x0, 0x0,
    0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
    0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
];
pub fn same_map(a: &Option<Arc<MapData>>, b: &Option<Arc<MapData>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{Entities, Kind};
    use horizon_protocol_47::{
        entities::EntityPacket,
        nbt::{Item, Meta},
    };
    #[test]
    fn late_map_patch_updates_only_its_rect_and_survives_frame_removal() {
        let mut entities = Entities::default();
        entities.apply(EntityPacket::SpawnObject {
            id: 7,
            kind: 71,
            position: [-32, 160, 0],
            yaw: 0,
            pitch: 0,
            data: 2,
            velocity: None,
        });
        let frame = entities.get(7).unwrap();
        assert_eq!(frame.kind, Kind::Object(71));
        assert_eq!(frame.position, [-0.5, 5.5, 0.96875]);
        let item = Item {
            id: 358,
            count: 1,
            damage: 12,
            nbt: None,
        };
        entities.apply(EntityPacket::Metadata {
            id: 7,
            entries: vec![(8, Meta::Item(Some(item))), (9, Meta::Byte(5))],
        });
        assert!(entities.get(7).unwrap().framed_map.is_none());
        entities.apply(EntityPacket::Map(MapUpdate {
            id: 12,
            scale: 2,
            icons: vec![[0x10, 4, 255]],
            rect: [126, 127, 2, 1],
            pixels: vec![5, 6],
        }));
        let first = entities.get(7).unwrap().framed_map.clone().unwrap();
        assert_eq!(first.pixels[16382..], [5, 6]);
        assert_eq!(first.pixels[0], 0);
        entities.apply(EntityPacket::Map(MapUpdate {
            id: 12,
            scale: 3,
            icons: vec![],
            rect: [0; 4],
            pixels: vec![],
        }));
        let frame = entities.get(7).unwrap();
        assert_eq!(frame.frame_rotation, 5);
        let next = frame.framed_map.clone().unwrap();
        assert!(!Arc::ptr_eq(&first, &next));
        assert_eq!(next.pixels[16382..], [5, 6]);
        assert!(next.icons.is_empty());
        entities.apply(EntityPacket::Destroy(vec![7]));
        assert_eq!(next.pixels[16382], 5);
        entities.clear_world();
        assert!(entities.profiles.state.maps.is_empty());
    }
}
