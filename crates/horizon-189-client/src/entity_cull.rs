//! Entity culling: a moving entity's model is skipped when every line of
//! sight from the eye to its box (the eight corners and the centre) passes
//! through an opaque full block. Name tags still draw, through walls as
//! vanilla draws them, so what is seen never changes: only models the depth
//! test would hide anyway are skipped.
//!
//! Block opacity comes from the mesher (`ColumnMesh::opaque`, one bit per
//! block of each section), so the render thread never touches the world.
//! Results are kept per entity for [`REFRESH`] and only entities within
//! [`REACH`] blocks are tested.
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// One section's opaque-cube bits, index `(y << 8) | (z << 4) | x`.
pub type Bits = [u64; 64];
/// A column's sections, bottom up; `None` where nothing is opaque.
pub type Sections = [Option<Box<Bits>>; 16];

/// How long a result stands before the rays are cast again.
pub const REFRESH: Duration = Duration::from_millis(50);
/// Entities farther than this are never culled (bounds the rays' cost).
pub const REACH: f64 = 64.0;

/// The opaque bits of one section, from `opaque(index)` over its 4096 blocks;
/// `None` when no block is opaque.
pub fn section_bits(opaque: impl Fn(usize) -> bool) -> Option<Box<Bits>> {
    let mut bits = Box::new([0u64; 64]);
    let mut any = false;
    for index in 0..4096 {
        if opaque(index) {
            bits[index >> 6] |= 1 << (index & 63);
            any = true;
        }
    }
    any.then_some(bits)
}

/// Opaque-block lookups through the loaded columns, remembering the last
/// column (rays walk through the same one for many steps).
pub struct Blocks<'a, F: Fn((i32, i32)) -> Option<&'a Sections>> {
    columns: F,
    last: Option<((i32, i32), Option<&'a Sections>)>,
}

impl<'a, F: Fn((i32, i32)) -> Option<&'a Sections>> Blocks<'a, F> {
    pub fn new(columns: F) -> Self {
        Self {
            columns,
            last: None,
        }
    }

    /// Whether the block at `[x, y, z]` is an opaque full cube. Unloaded
    /// columns and heights outside 0..256 are not.
    pub fn opaque(&mut self, [x, y, z]: [i32; 3]) -> bool {
        if !(0..256).contains(&y) {
            return false;
        }
        let key = (x >> 4, z >> 4);
        let column = match self.last {
            Some((last, column)) if last == key => column,
            _ => {
                let column = (self.columns)(key);
                self.last = Some((key, column));
                column
            }
        };
        let Some(bits) = column.and_then(|c| c[(y >> 4) as usize].as_deref()) else {
            return false;
        };
        let index = (((y & 15) << 8) | ((z & 15) << 4) | (x & 15)) as usize;
        bits[index >> 6] & (1 << (index & 63)) != 0
    }
}

/// Whether the segment from `from` to `to` crosses an opaque block, other
/// than the ones holding its two ends (Amanatides & Woo's voxel walk).
fn blocked<'a, F: Fn((i32, i32)) -> Option<&'a Sections>>(
    blocks: &mut Blocks<'a, F>,
    from: [f64; 3],
    to: [f64; 3],
) -> bool {
    let mut cell: [i32; 3] = std::array::from_fn(|a| from[a].floor() as i32);
    let end: [i32; 3] = std::array::from_fn(|a| to[a].floor() as i32);
    let delta: [f64; 3] = std::array::from_fn(|a| to[a] - from[a]);
    let step: [i32; 3] = std::array::from_fn(|a| if delta[a] > 0.0 { 1 } else { -1 });
    let span: [f64; 3] = std::array::from_fn(|a| {
        if delta[a] == 0.0 {
            f64::INFINITY
        } else {
            (1.0 / delta[a]).abs()
        }
    });
    let mut next: [f64; 3] = std::array::from_fn(|a| {
        if delta[a] == 0.0 {
            f64::INFINITY
        } else {
            let boundary = if delta[a] > 0.0 {
                f64::from(cell[a]) + 1.0
            } else {
                f64::from(cell[a])
            };
            ((boundary - from[a]) / delta[a]).abs()
        }
    });
    // Each step crosses one block face; a segment of length n crosses at most
    // about 3n of them.
    let limit = 3
        * (cell
            .iter()
            .zip(&end)
            .map(|(a, b)| (a - b).abs())
            .sum::<i32>()
            + 1);
    for _ in 0..limit {
        if cell == end {
            return false;
        }
        let axis = if next[0] <= next[1] && next[0] <= next[2] {
            0
        } else if next[1] <= next[2] {
            1
        } else {
            2
        };
        if next[axis] > 1.0 {
            return false;
        }
        cell[axis] += step[axis];
        next[axis] += span[axis];
        if cell != end && blocks.opaque(cell) {
            return true;
        }
    }
    false
}

/// Whether every line of sight from `eye` to the box `low`..`high` (corners,
/// pulled in slightly, and centre) is blocked. An eye inside an opaque block
/// hides nothing.
pub fn hidden<'a, F: Fn((i32, i32)) -> Option<&'a Sections>>(
    blocks: &mut Blocks<'a, F>,
    eye: [f64; 3],
    low: [f64; 3],
    high: [f64; 3],
) -> bool {
    if blocks.opaque(std::array::from_fn(|a| eye[a].floor() as i32)) {
        return false;
    }
    const INSET: f64 = 0.05;
    let centre: [f64; 3] = std::array::from_fn(|a| (low[a] + high[a]) * 0.5);
    if !blocked(blocks, eye, centre) {
        return false;
    }
    (0..8).all(|corner| {
        let at: [f64; 3] = std::array::from_fn(|a| {
            if corner & (1 << a) != 0 {
                high[a] - INSET
            } else {
                low[a] + INSET
            }
        });
        blocked(blocks, eye, at)
    })
}

/// Per-entity results, each recast after [`REFRESH`].
#[derive(Default)]
pub struct Cache {
    results: HashMap<i32, (bool, Instant)>,
}

impl Cache {
    /// Whether entity `id`, its feet at `feet`, is hidden from `eye`: the
    /// cached answer while fresh, otherwise cast again with `cast`.
    pub fn hidden(
        &mut self,
        id: i32,
        now: Instant,
        eye: [f64; 3],
        feet: [f64; 3],
        cast: impl FnOnce([f64; 3], [f64; 3]) -> bool,
    ) -> bool {
        let far = (0..3).map(|a| (feet[a] - eye[a]).powi(2)).sum::<f64>() > REACH * REACH;
        if far {
            return false;
        }
        if let Some(&(hidden, at)) = self.results.get(&id)
            && now.duration_since(at) < REFRESH
        {
            return hidden;
        }
        // A generous box: wider and taller than a player, so a model that
        // reaches past its feet's block is never cut off.
        let low = [feet[0] - 0.8, feet[1], feet[2] - 0.8];
        let high = [feet[0] + 0.8, feet[1] + 3.0, feet[2] + 0.8];
        let hidden = cast(low, high);
        self.results.insert(id, (hidden, now));
        hidden
    }

    pub fn len(&self) -> usize {
        self.results.len()
    }

    /// Forget entities that are gone.
    pub fn retain(&mut self, alive: impl Fn(i32) -> bool) {
        self.results.retain(|&id, _| alive(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opaque blocks at the given positions, in one column (0, 0).
    fn world(cells: &[[i32; 3]]) -> Sections {
        let mut sections: Sections = Default::default();
        for &[x, y, z] in cells {
            let bits = sections[(y >> 4) as usize].get_or_insert_with(|| Box::new([0; 64]));
            let index = (((y & 15) << 8) | (z << 4) | x) as usize;
            bits[index >> 6] |= 1 << (index & 63);
        }
        sections
    }

    #[test]
    fn a_wall_hides_what_is_wholly_behind_it_and_nothing_else() {
        // A wall at z = 8, x 0..16, y 60..70.
        let mut cells = Vec::new();
        for x in 0..16 {
            for y in 60..70 {
                cells.push([x, y, 8]);
            }
        }
        let column = world(&cells);
        let mut blocks = Blocks::new(|key| (key == (0, 0)).then_some(&column));
        let eye = [8.5, 61.6, 2.5];
        // Behind the wall: hidden.
        assert!(hidden(
            &mut blocks,
            eye,
            [7.7, 60.0, 11.7],
            [9.3, 63.0, 13.3]
        ));
        // In front of it: visible.
        assert!(!hidden(
            &mut blocks,
            eye,
            [7.7, 60.0, 4.7],
            [9.3, 63.0, 6.3]
        ));
        // Behind it but high enough to show over the top: visible.
        assert!(!hidden(
            &mut blocks,
            eye,
            [7.7, 80.0, 11.7],
            [9.3, 83.0, 13.3]
        ));
        // Unloaded columns hide nothing.
        let mut none = Blocks::new(|_| None);
        assert!(!hidden(
            &mut none,
            eye,
            [7.7, 60.0, 11.7],
            [9.3, 63.0, 13.3]
        ));
    }

    #[test]
    fn an_eye_inside_a_block_hides_nothing() {
        let column = world(&[[8, 61, 2], [8, 61, 8]]);
        let mut blocks = Blocks::new(|key| (key == (0, 0)).then_some(&column));
        assert!(!hidden(
            &mut blocks,
            [8.5, 61.5, 2.5],
            [8.2, 61.0, 11.2],
            [8.8, 62.0, 11.8]
        ));
    }

    #[test]
    fn section_bits_set_exactly_the_opaque_blocks() {
        let bits = section_bits(|index| index == 0 || index == 4095).expect("two blocks");
        assert_eq!(bits[0], 1);
        assert_eq!(bits[63], 1 << 63);
        assert_eq!(bits.iter().map(|w| w.count_ones()).sum::<u32>(), 2);
        assert!(section_bits(|_| false).is_none());
    }

    #[test]
    fn results_are_reused_while_fresh_and_far_entities_are_never_hidden() {
        let mut cache = Cache::default();
        let now = Instant::now();
        assert!(cache.hidden(1, now, [0.0; 3], [5.0, 0.0, 0.0], |_, _| true));
        // Fresh: the cast is not run again.
        assert!(cache.hidden(1, now, [0.0; 3], [5.0, 0.0, 0.0], |_, _| panic!("cached")));
        // Stale: cast again.
        let later = now + REFRESH;
        assert!(!cache.hidden(1, later, [0.0; 3], [5.0, 0.0, 0.0], |_, _| false));
        // Beyond reach: never hidden, nothing cast.
        assert!(!cache.hidden(2, now, [0.0; 3], [100.0, 0.0, 0.0], |_, _| panic!("far")));
        cache.retain(|id| id != 1);
        assert!(cache.results.is_empty());
    }
}
