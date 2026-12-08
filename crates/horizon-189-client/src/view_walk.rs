//! `RenderGlobal.setupTerrain`'s occlusion walk as vanilla runs it, every
//! frame and inside the view: breadth-first from the camera's section, never
//! stepping back toward the camera, leaving a section only through a face its
//! `VisGraph` joins to the face it was entered by, and stepping only into
//! sections inside the frustum (`camera.isBoundingBoxInFrustum`). A section
//! reachable only through ones out of view is never drawn.
//!
//! The loaded columns' visibility lives in a dense grid rebuilt when columns
//! change, so a frame's walk touches no hash map until it records its result.
use std::collections::{HashMap, VecDeque};

use crate::terrain::{FACES, sees};

#[derive(Default)]
pub struct ViewWalk {
    /// Smallest column key of the grid, and its size in columns.
    min: [i32; 2],
    size: [i32; 2],
    /// Per grid column: its sections' visibility, if loaded.
    visibility: Vec<Option<[u64; 16]>>,
    /// Per grid column: sections reached by the current walk.
    masks: Vec<u16>,
    /// Grid columns with a nonzero mask, to clear them cheaply.
    touched: Vec<u32>,
    queue: VecDeque<([i32; 3], u8, u8)>,
    /// The walk's result: reached sections of each reached column.
    reached: HashMap<(i32, i32), u16>,
    /// The camera section, view and fog limit the result belongs to.
    last: Option<([i32; 3], [[f32; 4]; 5], f32)>,
}

const NONE: u8 = 6;

impl ViewWalk {
    /// Rebuild the grid from the loaded columns' visibility.
    pub fn rebuild(&mut self, columns: impl Iterator<Item = ((i32, i32), [u64; 16])>) {
        let columns: Vec<_> = columns.collect();
        self.last = None;
        self.reached.clear();
        self.touched.clear();
        if columns.is_empty() {
            self.size = [0, 0];
            self.visibility.clear();
            self.masks.clear();
            return;
        }
        let (mut low, mut high) = ([i32::MAX; 2], [i32::MIN; 2]);
        for &((x, z), _) in &columns {
            low = [low[0].min(x), low[1].min(z)];
            high = [high[0].max(x), high[1].max(z)];
        }
        self.min = low;
        self.size = [high[0] - low[0] + 1, high[1] - low[1] + 1];
        let cells = (self.size[0] * self.size[1]) as usize;
        self.visibility.clear();
        self.visibility.resize(cells, None);
        self.masks.clear();
        self.masks.resize(cells, 0);
        for ((x, z), visibility) in columns {
            let index = self.index(x, z).expect("inside the grid");
            self.visibility[index] = Some(visibility);
        }
    }

    fn index(&self, x: i32, z: i32) -> Option<usize> {
        let (dx, dz) = (x - self.min[0], z - self.min[1]);
        (dx >= 0 && dz >= 0 && dx < self.size[0] && dz < self.size[1])
            .then(|| (dz * self.size[0] + dx) as usize)
    }

    fn loaded(&self, x: i32, z: i32) -> Option<(usize, &[u64; 16])> {
        let index = self.index(x, z)?;
        self.visibility[index].as_ref().map(|v| (index, v))
    }

    /// Walk from `start` for the view `planes` and fog `limit` (only to tell
    /// a new view from the last one), entering only sections for which
    /// `in_view` holds. A camera outside the loaded world reaches nothing,
    /// which callers read as "nothing occludes".
    pub fn walk(
        &mut self,
        start: [i32; 3],
        planes: [[f32; 4]; 5],
        limit: f32,
        in_view: impl Fn([i32; 3]) -> bool,
    ) {
        if self.last == Some((start, planes, limit)) {
            return;
        }
        self.last = Some((start, planes, limit));
        for &index in &self.touched {
            self.masks[index as usize] = 0;
        }
        self.touched.clear();
        self.reached.clear();
        let Some((first, _)) = self.loaded(start[0], start[2]) else {
            return;
        };
        if !(0..16).contains(&start[1]) {
            return;
        }
        self.masks[first] = 1 << start[1];
        self.touched.push(first as u32);
        self.queue.clear();
        self.queue.push_back((start, NONE, 0));
        while let Some((at, entered, directions)) = self.queue.pop_front() {
            let Some((_, sections)) = self.loaded(at[0], at[2]) else {
                continue;
            };
            let here = sections[at[1] as usize];
            for (face, step) in FACES.iter().enumerate() {
                if directions & (1 << (face ^ 1)) != 0 {
                    continue;
                }
                if entered != NONE && here & sees(usize::from(entered) ^ 1, face) == 0 {
                    continue;
                }
                let next = [at[0] + step[0], at[1] + step[1], at[2] + step[2]];
                if !(0..16).contains(&next[1]) {
                    continue;
                }
                let Some((index, _)) = self.loaded(next[0], next[2]) else {
                    continue;
                };
                let bit = 1u16 << next[1];
                if self.masks[index] & bit != 0 || !in_view(next) {
                    continue;
                }
                if self.masks[index] == 0 {
                    self.touched.push(index as u32);
                }
                self.masks[index] |= bit;
                self.queue
                    .push_back((next, face as u8, directions | 1 << face));
            }
        }
        for &index in &self.touched {
            let index = index as usize;
            let x = self.min[0] + index as i32 % self.size[0];
            let z = self.min[1] + index as i32 / self.size[0];
            self.reached.insert((x, z), self.masks[index]);
        }
    }

    /// The last walk's reached sections; `None` when it reached nothing.
    pub fn reached(&self) -> Option<&HashMap<(i32, i32), u16>> {
        (!self.reached.is_empty()).then_some(&self.reached)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::ALL_VISIBLE;

    fn grid(columns: &[((i32, i32), [u64; 16])]) -> ViewWalk {
        let mut walk = ViewWalk::default();
        walk.rebuild(columns.iter().copied());
        walk
    }

    #[test]
    fn with_everything_in_view_it_matches_the_frustum_free_walk() {
        let open = [ALL_VISIBLE; 16];
        let mut rock = [ALL_VISIBLE; 16];
        for section in &mut rock[..4] {
            *section = 0;
        }
        let mut columns = Vec::new();
        for x in -3..=3 {
            for z in -3..=3 {
                columns.push(((x, z), if (x + z) % 3 == 0 { rock } else { open }));
            }
        }
        let lookup = |key: (i32, i32)| columns.iter().find(|c| c.0 == key).map(|c| c.1);
        for start in [[0, 4, 0], [2, 1, -1], [-3, 15, 3], [1, 0, 1]] {
            let expected = crate::scene::reachable(start, lookup);
            let mut walk = grid(&columns);
            walk.walk(start, [[0.0; 4]; 5], 0.0, |_| true);
            assert_eq!(
                walk.reached().cloned().unwrap_or_default(),
                expected,
                "{start:?}"
            );
        }
    }

    #[test]
    fn sections_reached_only_through_ones_out_of_view_are_not_drawn() {
        let open = [ALL_VISIBLE; 16];
        let columns: Vec<_> = (0..4).map(|x| ((x, 0), open)).collect();
        let mut walk = grid(&columns);
        // Looking along +x, but column 1 is out of view: column 2 and 3 are
        // reachable only through it (no sideways columns are loaded).
        walk.walk([0, 4, 0], [[1.0; 4]; 5], 0.0, |s| s[0] != 1);
        let reached = walk.reached().expect("start reached");
        assert!(reached.contains_key(&(0, 0)));
        assert!(!reached.contains_key(&(1, 0)));
        assert!(!reached.contains_key(&(2, 0)));
        // The camera's own section is always reached, even out of view.
        let mut walk = grid(&columns);
        walk.walk([0, 4, 0], [[2.0; 4]; 5], 0.0, |_| false);
        assert_eq!(walk.reached().expect("start")[&(0, 0)], 1 << 4);
        // Outside the loaded world nothing is reached (nothing occludes).
        let mut walk = grid(&columns);
        walk.walk([9, 4, 0], [[3.0; 4]; 5], 0.0, |_| true);
        assert!(walk.reached().is_none());
    }

    #[test]
    fn a_new_view_reruns_and_the_same_view_reuses_the_walk() {
        let open = [ALL_VISIBLE; 16];
        let columns: Vec<_> = (0..3).map(|x| ((x, 0), open)).collect();
        let mut walk = grid(&columns);
        walk.walk([0, 4, 0], [[1.0; 4]; 5], 0.0, |_| true);
        assert!(walk.reached().expect("all")[&(2, 0)] != 0);
        // Same camera section and view: the predicate is not consulted.
        walk.walk([0, 4, 0], [[1.0; 4]; 5], 0.0, |_| panic!("reused"));
        walk.walk([0, 4, 0], [[4.0; 4]; 5], 0.0, |s| s[0] == 0);
        assert!(!walk.reached().expect("start").contains_key(&(2, 0)));
    }
}
